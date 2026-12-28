/*
Copyright (C) 1997-2001 Id Software, Inc.

This program is free software; you can redistribute it and/or
modify it under the terms of the GNU General Public License
as published by the Free Software Foundation; either version 2
of the License, or (at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program; if not, write to the Free Software
Foundation, Inc., 59 Temple Place - Suite 330, Boston, MA 02111-1307, USA.

*/

/*
** GLX_IMP.C -- Trinity3D addition.
**
** X11/GLX implementation of the OpenGL refresh import functions
** (GLimp_*) plus the keyboard/mouse entry points (RW_IN_*, KBD_*)
** that linux/vid_so.c expects to find in the refresh library.
**
** The original GPL release only shipped a Glide/SVGA based Linux
** OpenGL implementation (linux/rw_in_svgalib.c + gl_fxmesa.c),
** which targets APIs that no longer exist on modern systems.
** This file follows the structure of win32/glw_imp.c (OpenGL side)
** and linux/rw_x11.c (input side), adapted to GLX.  Fullscreen is
** reported as unavailable (rserr_invalid_fullscreen) so the caller
** transparently falls back to a window, exactly like a failed
** ChangeDisplaySettings call does on Win32.
*/

#include <assert.h>
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/keysym.h>
#include <GL/glx.h>

#include "../ref_gl/gl_local.h"
#include "../client/keys.h"
#include "../linux/rw_linux.h"

extern cvar_t *gl_drawbuffer;

/*****************************************************************************/
/* WINDOW / GLX STATE                                                        */
/*****************************************************************************/

static Display	*x_disp;
static Window	 x_win;
static GLXContext x_ctx;
static XVisualInfo *x_visinfo;
static int		 x_screen;

static qboolean	 glx_active = false;

#define STD_EVENT_MASK (StructureNotifyMask | KeyPressMask \
	     | KeyReleaseMask | ExposureMask | PointerMotionMask | \
	     ButtonPressMask | ButtonReleaseMask | FocusChangeMask)

/*
** Destroy the window and GLX context, but keep the Display open
** (GLimp_SetMode recreates the window at a new size).
*/
static void GLX_DestroyWindow (void)
{
	if (!x_disp)
		return;

	if (x_ctx)
	{
		glXMakeCurrent (x_disp, None, NULL);
		glXDestroyContext (x_disp, x_ctx);
		x_ctx = NULL;
	}

	if (x_win)
	{
		XDestroyWindow (x_disp, x_win);
		x_win = 0;
	}

	if (x_visinfo)
	{
		XFree (x_visinfo);
		x_visinfo = NULL;
	}

	glx_active = false;
}

/*
** Create the window and GLX context at the requested size.
*/
static qboolean GLX_CreateWindow (int width, int height)
{
	int attribs[] = {
		GLX_RGBA,
		GLX_RED_SIZE, 8,
		GLX_GREEN_SIZE, 8,
		GLX_BLUE_SIZE, 8,
		GLX_DEPTH_SIZE, 24,
		GLX_DOUBLEBUFFER,
		None
	};
	XSetWindowAttributes attr;
	unsigned long mask;
	Window root;
	int x, y;
	cvar_t *vid_xpos, *vid_ypos;

	if (!x_disp)
	{
		XInitThreads ();
		x_disp = XOpenDisplay (NULL);
		if (!x_disp)
		{
			ri.Con_Printf (PRINT_ALL, "GLX_CreateWindow() - could not open display\n");
			return false;
		}
		x_screen = DefaultScreen (x_disp);
	}

	x_visinfo = glXChooseVisual (x_disp, x_screen, attribs);
	if (!x_visinfo)
	{
		ri.Con_Printf (PRINT_ALL, "GLX_CreateWindow() - no matching GLX visual\n");
		return false;
	}

	root = RootWindow (x_disp, x_screen);

	vid_xpos = ri.Cvar_Get ("vid_xpos", "0", 0);
	vid_ypos = ri.Cvar_Get ("vid_ypos", "0", 0);
	x = (int)vid_xpos->value;
	y = (int)vid_ypos->value;

	memset (&attr, 0, sizeof (attr));
	attr.border_pixel = 0;
	attr.colormap = XCreateColormap (x_disp, root,
		x_visinfo->visual, AllocNone);
	attr.event_mask = STD_EVENT_MASK;
	mask = CWBorderPixel | CWColormap | CWEventMask;

	x_win = XCreateWindow (x_disp, root, x, y, width, height,
		0, x_visinfo->depth, InputOutput, x_visinfo->visual,
		mask, &attr);
	if (!x_win)
	{
		ri.Con_Printf (PRINT_ALL, "GLX_CreateWindow() - XCreateWindow failed\n");
		return false;
	}

	XStoreName (x_disp, x_win, "Quake 2");
	XMapWindow (x_disp, x_win);
	XFlush (x_disp);

	x_ctx = glXCreateContext (x_disp, x_visinfo, NULL, True);
	if (!x_ctx)
	{
		ri.Con_Printf (PRINT_ALL, "GLX_CreateWindow() - glXCreateContext failed\n");
		return false;
	}

	if (!glXMakeCurrent (x_disp, x_win, x_ctx))
	{
		ri.Con_Printf (PRINT_ALL, "GLX_CreateWindow() - glXMakeCurrent failed\n");
		return false;
	}

	glx_active = true;

	ri.Vid_NewWindow (width, height);

	return true;
}

/*****************************************************************************/
/* GLIMP ENTRY POINTS                                                        */
/*****************************************************************************/

/*
** GLimp_Init -- OS-specific OpenGL initialization.
*/
int GLimp_Init (void *hinstance, void *wndproc)
{
	(void)hinstance;
	(void)wndproc;
	return true;
}

/*
** GLimp_SetMode -- set the video mode (windowed only on X11).
*/
int GLimp_SetMode (int *pwidth, int *pheight, int mode, qboolean fullscreen)
{
	int width, height;

	ri.Con_Printf (PRINT_ALL, "Initializing OpenGL display\n");
	ri.Con_Printf (PRINT_ALL, "...setting mode %d:", mode);

	if (!ri.Vid_GetModeInfo (&width, &height, mode))
	{
		ri.Con_Printf (PRINT_ALL, " invalid mode\n");
		return rserr_invalid_mode;
	}

	ri.Con_Printf (PRINT_ALL, " %d %d %s\n", width, height, fullscreen ? "FS" : "W");

	/* destroy the existing window */
	if (glx_active)
		GLX_DestroyWindow ();

	gl_state.fullscreen = false;

	if (!GLX_CreateWindow (width, height))
		return rserr_invalid_mode;

	*pwidth = width;
	*pheight = height;

	if (fullscreen)
	{
		ri.Con_Printf (PRINT_ALL, "...fullscreen unavailable, using window\n");
		return rserr_invalid_fullscreen;
	}

	return rserr_ok;
}

/*
** GLimp_Shutdown
*/
void GLimp_Shutdown (void)
{
	GLX_DestroyWindow ();

	if (x_disp)
	{
		XCloseDisplay (x_disp);
		x_disp = NULL;
	}
}

/*
** GLimp_BeginFrame
*/
void GLimp_BeginFrame (float camera_separation)
{
	if (camera_separation < 0 && gl_state.stereo_enabled)
		qglDrawBuffer (GL_BACK_LEFT);
	else if (camera_separation > 0 && gl_state.stereo_enabled)
		qglDrawBuffer (GL_BACK_RIGHT);
	else
		qglDrawBuffer (GL_BACK);
}

/*
** GLimp_EndFrame
*/
void GLimp_EndFrame (void)
{
	int err;

	err = qglGetError ();
	assert (err == GL_NO_ERROR);

	if (gl_drawbuffer && stricmp (gl_drawbuffer->string, "GL_BACK") == 0)
	{
		if (x_disp && x_win)
			glXSwapBuffers (x_disp, x_win);
	}
}

/*
** GLimp_AppActivate
*/
void GLimp_AppActivate (qboolean active)
{
	if (!x_disp || !x_win)
		return;

	if (active)
	{
		XMapWindow (x_disp, x_win);
		XRaiseWindow (x_disp, x_win);
		XFlush (x_disp);
	}
}

/*****************************************************************************/
/* KEYBOARD / MOUSE (called by linux/vid_so.c through the refresh lib)       */
/*****************************************************************************/

static int			mx, my;
static int			p_mouse_x, p_mouse_y;
static int			mouse_x, mouse_y;
static qboolean		mouse_avail;
static int			mouse_buttonstate;
static int			mouse_oldbuttonstate;
static int			old_mouse_x, old_mouse_y;
static qboolean		mlooking;

static in_state_t	*in_state;

static cvar_t *_windowed_mouse;
static cvar_t *m_filter;
static cvar_t *in_mouse;
static cvar_t *sensitivity;
static cvar_t *lookstrafe;
static cvar_t *m_side;
static cvar_t *m_yaw;
static cvar_t *m_pitch;
static cvar_t *m_forward;
static cvar_t *freelook;

struct
{
	int key;
	int down;
} keyq[64];
static int keyq_head, keyq_tail;

static Key_Event_fp_t key_event_fp;

static void Force_CenterView_f (void)
{
	in_state->viewangles[PITCH] = 0;
}

static void RW_IN_MLookDown (void)
{
	mlooking = true;
}

static void RW_IN_MLookUp (void)
{
	mlooking = false;
	in_state->IN_CenterView_fp ();
}

void RW_IN_Init (in_state_t *in_state_p)
{
	in_state = in_state_p;

	_windowed_mouse = ri.Cvar_Get ("_windowed_mouse", "0", CVAR_ARCHIVE);
	m_filter = ri.Cvar_Get ("m_filter", "0", 0);
	in_mouse = ri.Cvar_Get ("in_mouse", "1", CVAR_ARCHIVE);
	freelook = ri.Cvar_Get ("freelook", "0", 0);
	lookstrafe = ri.Cvar_Get ("lookstrafe", "0", 0);
	sensitivity = ri.Cvar_Get ("sensitivity", "3", 0);
	m_pitch = ri.Cvar_Get ("m_pitch", "0.022", 0);
	m_yaw = ri.Cvar_Get ("m_yaw", "0.022", 0);
	m_forward = ri.Cvar_Get ("m_forward", "1", 0);
	m_side = ri.Cvar_Get ("m_side", "0.8", 0);

	ri.Cmd_AddCommand ("+mlook", RW_IN_MLookDown);
	ri.Cmd_AddCommand ("-mlook", RW_IN_MLookUp);
	ri.Cmd_AddCommand ("force_centerview", Force_CenterView_f);

	mouse_x = mouse_y = 0;
	mx = my = 0;
	p_mouse_x = vid.width / 2;
	p_mouse_y = vid.height / 2;
	mouse_avail = true;
}

void RW_IN_Shutdown (void)
{
	mouse_avail = false;
}

void RW_IN_Commands (void)
{
	int i;

	if (!mouse_avail)
		return;

	for (i = 0; i < 3; i++)
	{
		if ((mouse_buttonstate & (1 << i)) && !(mouse_oldbuttonstate & (1 << i)))
			in_state->Key_Event_fp (K_MOUSE1 + i, true);

		if (!(mouse_buttonstate & (1 << i)) && (mouse_oldbuttonstate & (1 << i)))
			in_state->Key_Event_fp (K_MOUSE1 + i, false);
	}
	mouse_oldbuttonstate = mouse_buttonstate;
}

void RW_IN_Move (usercmd_t *cmd)
{
	if (!mouse_avail)
		return;

	if (m_filter->value)
	{
		mouse_x = (mx + old_mouse_x) * 0.5;
		mouse_y = (my + old_mouse_y) * 0.5;
	}
	else
	{
		mouse_x = mx;
		mouse_y = my;
	}

	old_mouse_x = mx;
	old_mouse_y = my;

	if (!mouse_x && !mouse_y)
		return;

	mouse_x *= sensitivity->value;
	mouse_y *= sensitivity->value;

	if ((*in_state->in_strafe_state & 1) ||
		(lookstrafe->value && mlooking))
		cmd->sidemove += m_side->value * mouse_x;
	else
		in_state->viewangles[YAW] -= m_yaw->value * mouse_x;

	if ((mlooking || freelook->value) &&
		!(*in_state->in_strafe_state & 1))
		in_state->viewangles[PITCH] += m_pitch->value * mouse_y;
	else
		cmd->forwardmove -= m_forward->value * mouse_y;

	mx = my = 0;
}

void RW_IN_Frame (void)
{
}

void RW_IN_Activate (void)
{
}

/*
** Translate an X key event into a Quake key number.
** Mirrors XLateKey() in linux/rw_x11.c.
*/
static int XLateKey (XKeyEvent *ev)
{
	int key;
	char buf[64];
	KeySym keysym;

	key = 0;

	XLookupString (ev, buf, sizeof buf, &keysym, 0);

	switch (keysym)
	{
		case XK_KP_Page_Up:	 key = K_KP_PGUP; break;
		case XK_Page_Up:	 key = K_PGUP; break;
		case XK_KP_Page_Down: key = K_KP_PGDN; break;
		case XK_Page_Down:	 key = K_PGDN; break;
		case XK_KP_Home:	 key = K_KP_HOME; break;
		case XK_Home:		 key = K_HOME; break;
		case XK_KP_End:		 key = K_KP_END; break;
		case XK_End:		 key = K_END; break;
		case XK_KP_Left:	 key = K_KP_LEFTARROW; break;
		case XK_Left:		 key = K_LEFTARROW; break;
		case XK_KP_Right:	 key = K_KP_RIGHTARROW; break;
		case XK_Right:		 key = K_RIGHTARROW; break;
		case XK_KP_Down:	 key = K_KP_DOWNARROW; break;
		case XK_Down:		 key = K_DOWNARROW; break;
		case XK_KP_Up:		 key = K_KP_UPARROW; break;
		case XK_Up:			 key = K_UPARROW; break;
		case XK_Escape:		 key = K_ESCAPE; break;
		case XK_KP_Enter:	 key = K_KP_ENTER; break;
		case XK_Return:		 key = K_ENTER; break;
		case XK_Tab:		 key = K_TAB; break;
		case XK_F1:			 key = K_F1; break;
		case XK_F2:			 key = K_F2; break;
		case XK_F3:			 key = K_F3; break;
		case XK_F4:			 key = K_F4; break;
		case XK_F5:			 key = K_F5; break;
		case XK_F6:			 key = K_F6; break;
		case XK_F7:			 key = K_F7; break;
		case XK_F8:			 key = K_F8; break;
		case XK_F9:			 key = K_F9; break;
		case XK_F10:		 key = K_F10; break;
		case XK_F11:		 key = K_F11; break;
		case XK_F12:		 key = K_F12; break;
		case XK_BackSpace:	 key = K_BACKSPACE; break;
		case XK_KP_Delete:	 key = K_KP_DEL; break;
		case XK_Delete:		 key = K_DEL; break;
		case XK_Pause:		 key = K_PAUSE; break;
		case XK_Shift_L:
		case XK_Shift_R:	 key = K_SHIFT; break;
		case XK_Execute:
		case XK_Control_L:
		case XK_Control_R:	 key = K_CTRL; break;
		case XK_Alt_L:
		case XK_Meta_L:
		case XK_Alt_R:
		case XK_Meta_R:		 key = K_ALT; break;
		case XK_KP_Begin:	 key = K_KP_5; break;
		case XK_Insert:		 key = K_INS; break;
		case XK_KP_Insert:	 key = K_KP_INS; break;
		case XK_KP_Multiply:	 key = '*'; break;
		case XK_KP_Add:		 key = K_KP_PLUS; break;
		case XK_KP_Subtract:	 key = K_KP_MINUS; break;
		case XK_KP_Divide:	 key = K_KP_SLASH; break;

		default:
			key = *(unsigned char *)buf;
			if (key >= 'A' && key <= 'Z')
				key = key - 'A' + 'a';
			break;
	}

	return key;
}

static void GLX_GetEvent (void)
{
	XEvent x_event;
	int b;

	XNextEvent (x_disp, &x_event);
	switch (x_event.type)
	{
	case KeyPress:
		keyq[keyq_head].key = XLateKey (&x_event.xkey);
		keyq[keyq_head].down = true;
		keyq_head = (keyq_head + 1) & 63;
		break;
	case KeyRelease:
		keyq[keyq_head].key = XLateKey (&x_event.xkey);
		keyq[keyq_head].down = false;
		keyq_head = (keyq_head + 1) & 63;
		break;

	case MotionNotify:
		if (_windowed_mouse && _windowed_mouse->value)
		{
			mx += ((int)x_event.xmotion.x - (int)(vid.width / 2));
			my += ((int)x_event.xmotion.y - (int)(vid.height / 2));

			XSelectInput (x_disp, x_win, STD_EVENT_MASK & ~PointerMotionMask);
			XWarpPointer (x_disp, None, x_win, 0, 0, 0, 0,
				(vid.width / 2), (vid.height / 2));
			XSelectInput (x_disp, x_win, STD_EVENT_MASK);
		}
		else
		{
			mx = ((int)x_event.xmotion.x - (int)p_mouse_x);
			my = ((int)x_event.xmotion.y - (int)p_mouse_y);
			p_mouse_x = x_event.xmotion.x;
			p_mouse_y = x_event.xmotion.y;
		}
		break;

	case ButtonPress:
		b = -1;
		if (x_event.xbutton.button == 1)
			b = 0;
		else if (x_event.xbutton.button == 2)
			b = 2;
		else if (x_event.xbutton.button == 3)
			b = 1;
		if (b >= 0)
			mouse_buttonstate |= 1 << b;
		break;

	case ButtonRelease:
		b = -1;
		if (x_event.xbutton.button == 1)
			b = 0;
		else if (x_event.xbutton.button == 2)
			b = 2;
		else if (x_event.xbutton.button == 3)
			b = 1;
		if (b >= 0)
			mouse_buttonstate &= ~(1 << b);
		break;
	}
}

void KBD_Init (Key_Event_fp_t fp)
{
	key_event_fp = fp;
}

void KBD_Update (void)
{
	if (x_disp)
	{
		while (XPending (x_disp))
			GLX_GetEvent ();
		while (keyq_head != keyq_tail)
		{
			key_event_fp (keyq[keyq_tail].key, keyq[keyq_tail].down);
			keyq_tail = (keyq_tail + 1) & 63;
		}
	}
}

void KBD_Close (void)
{
}
