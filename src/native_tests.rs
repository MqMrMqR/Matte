//! Hidden Win32 windows exercise hit testing and blackout exits without
//! covering the desktop or registering any global keys.
use super::*;

#[test]
fn native_mask_and_exit_messages() {
    unsafe {
        let class = WNDCLASSW {
            hInstance: GetModuleHandleW(null()),
            lpszClassName: w!("Matte.Mask"),
            lpfnWndProc: Some(overlay),
            style: CS_DBLCLKS,
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&class), 0);
        let mut mask = Window::create(Mask::default(), None).unwrap();
        let center = (100 << 16) | 100;
        assert_eq!(
            SendMessageW(mask.h, WM_NCHITTEST, 0, center),
            HTCAPTION as isize
        );
        assert_eq!(SendMessageW(mask.h, WM_NCHITTEST, 0, 0), HTTOPLEFT as isize);
        mask.apply(Mask {
            locked: true,
            ..Mask::default()
        })
        .unwrap();
        assert_eq!(
            SendMessageW(mask.h, WM_NCHITTEST, 0, center),
            HTTRANSPARENT as isize
        );
        let flags = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        assert_eq!(GetWindowLongW(mask.h, GWL_EXSTYLE) as u32 & flags, flags);
        for style in [
            Effect::Fade,
            Effect::Zoom,
            Effect::Wipe,
            Effect::Curtain,
            Effect::Iris,
        ] {
            mask.frame(style, 0.5);
            if style != Effect::Fade {
                let region = CreateRectRgn(0, 0, 0, 0);
                assert!(GetWindowRgn(mask.h, region) > 1);
                assert_eq!(PtInRegion(region, 359, 219), 0);
                DeleteObject(region);
            }
            mask.frame(style, 1.);
            let mut alpha = 0;
            assert_ne!(
                GetLayeredWindowAttributes(mask.h, null_mut(), &mut alpha, null_mut()),
                0
            );
            assert_eq!(alpha, 255);
        }
        let handle = mask.h;
        drop(mask);
        assert_eq!(IsWindow(handle), 0);
        let black = Window::create(Mask::default(), Some(true)).unwrap();
        for msg in [WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_RBUTTONUP, WM_CLOSE] {
            SendMessageW(black.h, msg, VK_ESCAPE as usize, 0);
            assert_eq!(next().unwrap()["cmd"], "end");
        }
        control(null_mut(), WM_TIMER, 8, 0);
        assert_eq!(next().unwrap()["cmd"], "end");
    }
}

#[test]
fn pixels_are_bgra_and_alpha_is_composited() {
    let path = std::env::temp_dir().join(format!("matte-{}.png", std::process::id()));
    let img = image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 128]));
    img.save(&path).unwrap();
    let surface = Surface::load(&Mask {
        color: "#0000ff".into(),
        image: path.to_string_lossy().into_owned(),
        ..Mask::default()
    })
    .unwrap();
    assert_eq!(&surface.pixels.unwrap().as_raw()[..3], &[127, 0, 128]);
    std::fs::remove_file(path).unwrap();
}
