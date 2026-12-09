use super::{
    action_row, area, bedroom, hero, label, paint, pet, rgb, GuestPet, LargePet, PixelOutput,
    Region, BROWN, CREAM, PAPER, PETS, PLUM, WIDTH,
};

pub(super) const DOORSTEP_ENVELOPE: Region = area(201, 202, 30, 21);

pub(super) fn draw_envelope<D: PixelOutput>(out: &mut D) -> Result<(), D::Error> {
    let (x, y, w, h) = DOORSTEP_ENVELOPE.bounds();
    paint(
        out,
        &[
            (x + 2, y + 2, w - 2, h - 2, PLUM),
            (x, y, w - 2, h - 3, PAPER),
            (x + 2, y + 3, 5, 2, BROWN),
            (x + 7, y + 5, 4, 2, BROWN),
            (x + 11, y + 7, 5, 2, BROWN),
            (x + 16, y + 5, 4, 2, BROWN),
            (x + 20, y + 3, 5, 2, BROWN),
            (x + 11, y + 9, 5, 4, rgb(195, 115, 129)),
        ],
    )
}

pub(super) fn draw_doorstep<D: PixelOutput>(
    out: &mut D,
    host: usize,
    visitor: u8,
    later: bool,
    waving: bool,
) -> Result<(), D::Error> {
    bedroom(out)?;
    paint(
        out,
        &[
            (148, 77, 84, 150, BROWN),
            (153, 82, 74, 144, rgb(104, 85, 117)),
            (160, 88, 59, 137, rgb(141, 122, 153)),
            (220, 87, 7, 139, PLUM),
            (143, 226, 94, 8, BROWN),
        ],
    )?;
    if host == 0 {
        hero(out, 0, false, 1)?;
    } else {
        pet(&mut LargePet(out), host, 0, false, 1)?;
    }
    pet(
        &mut GuestPet(out),
        usize::from(visitor),
        u8::from(waving),
        false,
        u8::from(waving),
    )?;
    if waving {
        paint(out, &[(213, 171, 5, 2, PAPER), (216, 164, 2, 5, PAPER)])?;
    }
    out.fill(0, 0, WIDTH, 87, CREAM)?;
    out.fill(0, 85, WIDTH, 2, BROWN)?;
    label(out, "У ДВЕРИ", 16, 27, 2, PLUM)?;
    label(out, PETS[usize::from(visitor)], 16, 51, 2, PLUM)?;
    action_row(out, ["ПРИВЕТ", "ПОЗЖЕ"], u8::from(later))
}
