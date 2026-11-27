use sdl2::{rect::Rect, render::ClippingRect};

extern crate sdl2;

#[test]
fn clipping_rect_intersection() {
    // a zero area clipping rect intersecting with anything else gives zero
    assert_eq!(
        ClippingRect::Zero.intersection(ClippingRect::Zero),
        ClippingRect::Zero
    );
    assert_eq!(
        ClippingRect::Zero.intersection(ClippingRect::None),
        ClippingRect::Zero
    );
    assert_eq!(
        ClippingRect::Zero.intersection(ClippingRect::Some(Rect::new(0, 0, 1, 1))),
        ClippingRect::Zero
    );

    // none gives whatever the arg was
    assert_eq!(
        ClippingRect::None.intersection(ClippingRect::Zero),
        ClippingRect::Zero
    );
    assert_eq!(
        ClippingRect::None.intersection(ClippingRect::None),
        ClippingRect::None
    );
    assert_eq!(
        ClippingRect::None.intersection(ClippingRect::Some(Rect::new(0, 0, 1, 1))),
        ClippingRect::Some(Rect::new(0, 0, 1, 1))
    );

    assert_eq!(
        ClippingRect::Some(Rect::new(0, 0, 1, 1)).intersection(ClippingRect::Zero),
        ClippingRect::Zero
    );
    assert_eq!(
        ClippingRect::Some(Rect::new(0, 0, 1, 1)).intersection(ClippingRect::None),
        ClippingRect::Some(Rect::new(0, 0, 1, 1))
    );
    assert_eq!(
        ClippingRect::Some(Rect::new(0, 0, 10, 10))
            .intersection(ClippingRect::Some(Rect::new(20, 20, 1, 1))),
        ClippingRect::Zero
    );

    assert_eq!(
        ClippingRect::Some(Rect::new(0, 0, 10, 10))
            .intersection(ClippingRect::Some(Rect::new(5, 5, 10, 10))),
        ClippingRect::Some(Rect::new(5, 5, 5, 5))
    );
}

#[test]
fn clipping_rect_intersect_rect() {
    assert_eq!(ClippingRect::Zero.intersect_rect(None), ClippingRect::Zero);
    assert_eq!(
        ClippingRect::Zero.intersect_rect(Rect::new(0, 0, 1, 1)),
        ClippingRect::Zero
    );

    assert_eq!(ClippingRect::None.intersect_rect(None), ClippingRect::Zero);
    assert_eq!(
        ClippingRect::None.intersect_rect(Rect::new(0, 0, 1, 1)),
        ClippingRect::Some(Rect::new(0, 0, 1, 1))
    );

    assert_eq!(
        ClippingRect::Some(Rect::new(0, 0, 1, 1)).intersect_rect(None),
        ClippingRect::Zero
    );
    assert_eq!(
        ClippingRect::Some(Rect::new(0, 0, 10, 10)).intersect_rect(Rect::new(5, 5, 10, 10)),
        ClippingRect::Some(Rect::new(5, 5, 5, 5))
    );
    assert_eq!(
        ClippingRect::Some(Rect::new(0, 0, 10, 10)).intersect_rect(Rect::new(20, 20, 1, 1)),
        ClippingRect::Zero
    );
}

#[test]
fn texture_update_rejects_short_pixel_data() {
    use sdl2::pixels::PixelFormatEnum;
    use sdl2::render::UpdateTextureError;
    use sdl2::surface::Surface;

    let canvas = Surface::new(4, 4, PixelFormatEnum::RGBA8888)
        .unwrap()
        .into_canvas()
        .unwrap();
    let texture_creator = canvas.texture_creator();
    let mut texture = texture_creator
        .create_texture_static(PixelFormatEnum::RGBA8888, 4, 4)
        .unwrap();

    // one pixel for the whole texture (#814)
    assert!(matches!(
        texture.update(None, &[1, 2, 3, 4], 4 * 4),
        Err(UpdateTextureError::PixelDataTooShort {
            length: 4,
            min_length: 64
        })
    ));
    // pitch shorter than a row
    assert!(matches!(
        texture.update(None, &[0; 64], 4),
        Err(UpdateTextureError::PitchTooSmall {
            pitch: 4,
            min_pitch: 16
        })
    ));
    assert!(matches!(
        texture.update(Rect::new(1, 1, 2, 2), &[0; 15], 2 * 4),
        Err(UpdateTextureError::PixelDataTooShort {
            length: 15,
            min_length: 16
        })
    ));

    assert!(texture.update(None, &[0; 64], 4 * 4).is_ok());
    assert!(texture
        .update(Rect::new(1, 1, 2, 2), &[0; 16], 2 * 4)
        .is_ok());
}
