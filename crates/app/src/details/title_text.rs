//! The Text card: a title's font, size, colour, box, outline, shadow and
//! place over its style. The clamps are `Editor::edit_title_text`'s; the monitor, export
//! and contact sheets all draw from `openreel_media::clip_title_look`.

use eddie_core::Editor;
use openreel_engine::{
    Clip, ClipId, MAX_OUTLINE, MAX_SHADOW_BLUR, MAX_SHADOW_DISTANCE, MAX_TEXT_SIZE, MIN_TEXT_SIZE,
    Property, Rgb, TextAlign, TextLook,
};
use rune::{Color, Cursor, El, LineCap, Shape, TextStyle, el, row};

use super::BUTTON_GAP;
use super::fields::{Field, set_colour};
use super::keys::{self, KEY_SPACE};
use super::rows::{button_row, prop_row, section, slider_row, value_field};
use super::styles::{Select, select};
use crate::app::Ui;
use crate::icons;
use crate::theme::{self, Variant, c};

/// The colours a swatch row offers, as CapCut's text palette starts.
pub(super) const PALETTE: [(&str, Rgb); 10] = [
    ("White", Rgb(255, 255, 255)),
    ("Black", Rgb(0, 0, 0)),
    ("Yellow", Rgb(255, 214, 0)),
    ("Orange", Rgb(255, 138, 0)),
    ("Red", Rgb(255, 59, 48)),
    ("Pink", Rgb(255, 79, 163)),
    ("Purple", Rgb(168, 85, 247)),
    ("Blue", Rgb(59, 130, 246)),
    ("Cyan", Rgb(34, 211, 238)),
    ("Green", Rgb(34, 197, 94)),
];

pub(super) const SWATCH_GAP: f32 = 6.0;

/// `clip` is the title posed at the playhead: its keyed size and place
/// are the ones there.
pub(super) fn card(ui: &Ui, id: ClipId, clip: &Clip, value_w: f32, card_inner: f32) -> El {
    let key = |properties, key, what| keys::button(ui, id, clip, properties, key, what);
    let drawn = openreel_media::drawn_text(clip);
    let box_on = drawn.box_opacity.unwrap_or(0.0) > 0.0;
    let outline_on = drawn.outline.unwrap_or(0.0) > 0.0;
    let shadow_on = drawn.shadow_opacity.unwrap_or(0.0) > 0.0;
    let mut rows = vec![
        font_row(ui, &drawn),
        faces(id, &drawn),
        slider_row(
            ui,
            id,
            "Size",
            Field::TextSize,
            clip.text.size.log2() as f32,
            MIN_TEXT_SIZE.log2() as f32..=MAX_TEXT_SIZE.log2() as f32,
            value_w - KEY_SPACE,
            size_at,
            "Size of the text against its style's; it grows upward",
        )
        .child(key(&[Property::Scale], "details-key-text-size", "size")),
        colour_row(ui, Field::TextColor, "Colour", "The colour of the letters"),
        swatches(id, Field::TextColor, drawn.color, None, card_inner),
        colour_row(
            ui,
            Field::BoxColor,
            "Box",
            "The colour of the box behind the text",
        ),
        swatches(
            id,
            Field::BoxColor,
            drawn.box_color,
            Some(box_on),
            card_inner,
        ),
        slider_row(
            ui,
            id,
            "Box opacity",
            Field::BoxOpacity,
            drawn.box_opacity.unwrap_or(0.0) as f32,
            0.0..=1.0,
            value_w,
            |e, id, v| e.edit_title_text(id, |t| t.box_opacity = Some(f64::from(v))),
            "How solid the box is; 0% draws none",
        ),
        colour_row(
            ui,
            Field::OutlineColor,
            "Outline",
            "The colour of the line round each letter",
        ),
        swatches(
            id,
            Field::OutlineColor,
            drawn.outline_color,
            Some(outline_on),
            card_inner,
        ),
        slider_row(
            ui,
            id,
            "Thickness",
            Field::Outline,
            drawn.outline.unwrap_or(0.0) as f32,
            0.0..=MAX_OUTLINE as f32,
            value_w,
            |e, id, v| e.edit_title_text(id, |t| t.outline = Some(f64::from(v))),
            "How thick the outline is, as a share of the text size; 0% draws none",
        ),
        colour_row(
            ui,
            Field::ShadowColor,
            "Shadow",
            "The colour of the shadow under the letters",
        ),
        swatches(
            id,
            Field::ShadowColor,
            drawn.shadow_color,
            Some(shadow_on),
            card_inner,
        ),
        slider_row(
            ui,
            id,
            "Opacity",
            Field::ShadowOpacity,
            drawn.shadow_opacity.unwrap_or(0.0) as f32,
            0.0..=1.0,
            value_w,
            |e, id, v| e.edit_title_text(id, |t| t.shadow_opacity = Some(f64::from(v))),
            "How dark the shadow is; 0% draws none",
        ),
    ];
    // How the shadow falls, only while there is one.
    if shadow_on {
        rows.extend([
            slider_row(
                ui,
                id,
                "Distance",
                Field::ShadowDistance,
                clip.text.shadow_distance as f32,
                0.0..=MAX_SHADOW_DISTANCE as f32,
                value_w,
                |e, id, v| e.edit_title_text(id, |t| t.shadow_distance = f64::from(v)),
                "How far the shadow falls from the letters, as a share of the text size",
            ),
            slider_row(
                ui,
                id,
                "Angle",
                Field::ShadowAngle,
                clip.text.shadow_angle as f32,
                -180.0..=180.0,
                value_w,
                angle_at,
                "Which way the shadow falls, clockwise from straight right: 45° is down and right, 90° straight down",
            ),
            slider_row(
                ui,
                id,
                "Blur",
                Field::ShadowBlur,
                clip.text.shadow_blur as f32,
                0.0..=MAX_SHADOW_BLUR as f32,
                value_w,
                |e, id, v| e.edit_title_text(id, |t| t.shadow_blur = f64::from(v)),
                "How soft the shadow's edge is, as a share of the text size; 0% is sharp",
            ),
        ]);
    }
    rows.extend([
        position(ui, value_w - KEY_SPACE).child(key(
            &[Property::X, Property::Y],
            "details-key-text-position",
            "position",
        )),
        buttons(id, clip, card_inner),
    ]);
    section("Text", rows)
}

/// The font list, as wide as the fields under it, so every name fits.
fn font_row(ui: &Ui, drawn: &TextLook) -> El {
    let font = drawn.font.unwrap_or_default();
    prop_row(
        "Font",
        "The typeface the text is drawn in. Eddie carries each one, so it exports as it previews",
        select(
            "details-text-font",
            font.family(),
            "Pick the typeface",
            Select::Font,
            ui.details.select == Some(Select::Font),
        )
        .grow(1.0)
        .min_w(0.0),
    )
}

/// Bold and Italic under the font list, each dimmed and inert where the
/// font has no such face, then how the lines line up.
fn faces(id: ClipId, drawn: &TextLook) -> El {
    let font = drawn.font.unwrap_or_default();
    let toggle = |key: &str,
                  letter: &str,
                  look: TextStyle,
                  what: &str,
                  on: bool,
                  has: bool,
                  flip: fn(&mut TextLook)| {
        let help = if has {
            format!("{what} letters")
        } else {
            format!("{} has no {} face", font.family(), what.to_lowercase())
        };
        let button = theme::letter_button(key, letter, look, &help, on, has);
        if has {
            button.on_press(move |ui: &mut Ui| ui.editor.edit_title_text(id, flip))
        } else {
            button
        }
    };
    row()
        .w_full()
        .gap(SWATCH_GAP)
        .py(2.0)
        .child(toggle(
            "details-text-bold",
            "B",
            TextStyle::new(16.0, 700.0),
            "Bold",
            drawn.bold,
            font.has_bold(),
            |t| t.bold = !t.bold,
        ))
        .child(toggle(
            "details-text-italic",
            "I",
            TextStyle::new(16.0, 400.0).italic(),
            "Italic",
            drawn.italic,
            font.has_italic(),
            |t| t.italic = !t.italic,
        ))
        .child(el().w(SWATCH_GAP))
        .children(TextAlign::ALL.map(|align| {
            let help = match align {
                TextAlign::Left => "Line the text up on the left, at the left margin",
                TextAlign::Center => "Centre the text",
                TextAlign::Right => "Line the text up on the right, at the right margin",
            };
            theme::icon_button(
                &format!("details-text-align-{}", align.as_str()),
                icons::align(align, c().foreground),
                help,
                drawn.align == Some(align),
                true,
            )
            .on_press(move |ui: &mut Ui| {
                ui.editor.edit_title_text(id, |t| t.align = Some(align));
            })
        }))
}

/// The Size slider's handle at `position`, log2 of the size, in the
/// hundredths the field shows. A step too small to change them still moves
/// one hundredth, so the arrow keys never stick at the small end.
fn size_at(editor: &mut Editor, id: ClipId, position: f32) {
    let playhead = editor.playhead;
    let Some(current) = editor
        .timeline
        .clip(id)
        .map(|clip| clip.text_at(playhead).size)
    else {
        return;
    };
    let wanted = 2f64.powf(f64::from(position));
    let mut size = (wanted * 100.0).round() / 100.0;
    if size == current && wanted != current {
        size += if wanted > current { 0.01 } else { -0.01 };
    }
    editor.edit_title_text(id, |t| t.size = size);
}

/// The Angle slider's handle at `position`, in the whole degrees the
/// field shows; a step too small to change them still turns one degree.
fn angle_at(editor: &mut Editor, id: ClipId, position: f32) {
    let Some(current) = editor.timeline.clip(id).map(|clip| clip.text.shadow_angle) else {
        return;
    };
    let wanted = f64::from(position);
    let mut angle = wanted.round();
    if angle == current && wanted != current {
        angle += (wanted - current).signum();
    }
    editor.edit_title_text(id, |t| t.shadow_angle = angle);
}

/// A labelled `#RRGGBB` field.
fn colour_row(ui: &Ui, field: Field, label: &str, help: &str) -> El {
    let help = format!("{help}. Type any colour as #RRGGBB, or pick one below");
    prop_row(
        label,
        &help,
        value_field(ui, field, help.clone()).grow(1.0).min_w(0.0),
    )
}

/// A row of colours to pick for `field`, the one `current` shows ringed.
/// `on` is whether a box or outline is drawn; it adds a None swatch first.
fn swatches(id: ClipId, field: Field, current: Option<Rgb>, on: Option<bool>, width: f32) -> El {
    // One size in every row: the rows with a None swatch first set it.
    let most = PALETTE.len() + 1;
    let side = ((width - SWATCH_GAP * (most - 1) as f32) / most as f32)
        .floor()
        .min(24.0);
    let count = PALETTE.len() + usize::from(on.is_some());
    let what = match field {
        Field::BoxColor => "box",
        Field::OutlineColor => "outline",
        Field::ShadowColor => "shadow",
        _ => "text",
    };
    let mut swatches = Vec::with_capacity(count);
    if let Some(on) = on {
        swatches.push(
            swatch(
                format!("{}-none", field_key(field)),
                side,
                None,
                !on,
                &format!("No {what}"),
            )
            .on_press(move |ui: &mut Ui| {
                ui.editor.edit_title_text(id, |t| match field {
                    Field::BoxColor => t.box_opacity = Some(0.0),
                    Field::ShadowColor => t.shadow_opacity = Some(0.0),
                    _ => t.outline = Some(0.0),
                });
            }),
        );
    }
    for (name, colour) in PALETTE {
        let current = on != Some(false) && current == Some(colour);
        swatches.push(
            swatch(
                format!("{}-{}", field_key(field), name.to_lowercase()),
                side,
                Some(colour),
                current,
                &format!("{name} {what} ({})", colour.hex()),
            )
            .on_press(move |ui: &mut Ui| set_colour(&mut ui.editor, id, field, colour)),
        );
    }
    row().w_full().gap(SWATCH_GAP).py(2.0).children(swatches)
}

fn field_key(field: Field) -> &'static str {
    match field {
        Field::BoxColor => "details-box",
        Field::OutlineColor => "details-outline",
        Field::ShadowColor => "details-shadow",
        _ => "details-text",
    }
}

/// One colour to pick, or none (a slashed empty square).
pub(super) fn swatch(key: String, side: f32, colour: Option<Rgb>, current: bool, help: &str) -> El {
    let c = c();
    let mut swatch = el()
        .key(key)
        .size(side, side)
        .radius(theme::R_SM)
        .border(1.0, Color::WHITE.alpha(0.16))
        .cursor(Cursor::Pointer)
        .role("option")
        .label(help.to_owned())
        .help(format!("Use {}", help.to_lowercase()));
    swatch = match colour {
        Some(colour) => swatch.fill(rune::color::hex(&colour.hex()).expect("a colour from bytes")),
        None => swatch.shape(Shape::new().view_box(side, side).line(
            [4.0, side - 4.0],
            [side - 4.0, 4.0],
            1.5,
            LineCap::Round,
            c.destructive,
        )),
    };
    if current {
        // Ringed apart from its colour, so the blue swatch shows it too.
        swatch.outline(2.0, 1.5, c.brand)
    } else {
        swatch.hover(c.secondary)
    }
}

fn position(ui: &Ui, value_w: f32) -> El {
    let half = (value_w - BUTTON_GAP) / 2.0;
    prop_row(
        "Position",
        "Move the text from its style's place, in percent of the canvas: right and down are positive. Or drag it on the monitor",
        row()
            .grow(1.0)
            .min_w(0.0)
            .gap(BUTTON_GAP)
            .child(
                value_field(
                    ui,
                    Field::TextX,
                    "Across: percent of the canvas width, right is positive".to_owned(),
                )
                .w(half),
            )
            .child(
                value_field(
                    ui,
                    Field::TextY,
                    "Down: percent of the canvas height, down is positive".to_owned(),
                )
                .w(half),
            ),
    )
}

/// Reset, and on a caption, a button that gives every caption its look.
fn buttons(id: ClipId, clip: &Clip, card_inner: f32) -> El {
    let mut buttons = vec![
        theme::button(
            "details-text-reset",
            "Reset",
            Variant::Secondary,
            "Draw the text as its style does: font, alignment, size, colours, box, outline, shadow and place, without size or position keys",
            true,
        )
        .on_press(move |ui: &mut Ui| {
            ui.details.discard_focus();
            if let Some(clip) = ui.editor.timeline.clip_mut(id) {
                for property in [Property::X, Property::Y, Property::Scale] {
                    clip.keyframes.clear(property);
                }
            }
            ui.editor.edit_title_text(id, |t| *t = TextLook::default());
        }),
    ];
    if clip.title_style.is_caption() {
        buttons.push(
            theme::button(
                "details-text-all-captions",
                "Apply to all",
                Variant::Secondary,
                "Give every caption this one's style, font, alignment, size, colours, box, outline, shadow and place. Lower thirds keep theirs",
                true,
            )
            .on_press(move |ui: &mut Ui| {
                ui.editor.apply_look_to_captions(id);
            }),
        );
    }
    button_row(buttons, card_inner).py(2.0)
}
