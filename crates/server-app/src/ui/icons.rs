//! Les icônes de la barre latérale, dessinées au peintre dans un carré de 24 (traits de 1,75,
//! comme les maquettes). Aucune police ni image : rien à embarquer.

use eframe::egui::{pos2, Color32, Painter, Rect, Shape, Stroke, Vec2};
use ostal_server_app::dest::Page;

/// Un trait de l'icône, en coordonnées de 24.
enum Part {
    /// Une ligne brisée.
    Line(&'static [(f32, f32)]),
    /// Un cercle : centre et rayon.
    Circle(f32, f32, f32),
}

use Part::{Circle, Line};

fn parts(page: Page) -> &'static [Part] {
    match page {
        // Maison.
        Page::Overview => &[Line(&[
            (3.0, 11.0),
            (12.0, 3.5),
            (21.0, 11.0),
            (19.0, 11.0),
            (19.0, 20.5),
            (5.0, 20.5),
            (5.0, 11.0),
            (3.0, 11.0),
        ])],
        // Ampoule.
        Page::Devices => &[
            Circle(12.0, 9.0, 6.0),
            Line(&[(9.0, 18.0), (15.0, 18.0)]),
            Line(&[(10.0, 21.5), (14.0, 21.5)]),
        ],
        // Caméra.
        Page::Cameras | Page::Descriptions => &[
            Line(&[
                (3.0, 7.0),
                (15.0, 7.0),
                (15.0, 17.0),
                (3.0, 17.0),
                (3.0, 7.0),
            ]),
            Line(&[(15.0, 11.0), (21.0, 7.5), (21.0, 16.5), (15.0, 13.0)]),
        ],
        // Horloge.
        Page::History => &[
            Circle(12.0, 12.0, 9.0),
            Line(&[(12.0, 7.0), (12.0, 12.0), (15.5, 14.0)]),
        ],
        // Écran.
        Page::Computers => &[
            Line(&[
                (3.0, 4.0),
                (21.0, 4.0),
                (21.0, 16.0),
                (3.0, 16.0),
                (3.0, 4.0),
            ]),
            Line(&[(8.0, 20.5), (16.0, 20.5)]),
            Line(&[(12.0, 16.0), (12.0, 20.5)]),
        ],
        // Téléphone.
        Page::Remote => &[
            Line(&[
                (7.0, 3.0),
                (17.0, 3.0),
                (17.0, 21.0),
                (7.0, 21.0),
                (7.0, 3.0),
            ]),
            Line(&[(11.0, 18.0), (13.0, 18.0)]),
        ],
        // Cloche.
        Page::Notifications => &[
            Line(&[
                (4.0, 17.0),
                (6.0, 15.0),
                (6.0, 10.0),
                (8.0, 6.0),
                (12.0, 4.5),
                (16.0, 6.0),
                (18.0, 10.0),
                (18.0, 15.0),
                (20.0, 17.0),
                (4.0, 17.0),
            ]),
            Line(&[(10.0, 21.0), (14.0, 21.0)]),
        ],
        // Éclair.
        Page::Shortcuts => &[Line(&[
            (13.0, 2.5),
            (4.0, 14.0),
            (11.0, 14.0),
            (10.0, 21.5),
            (20.0, 10.0),
            (13.0, 10.0),
            (13.0, 2.5),
        ])],
        // Personnes.
        Page::Accounts => &[
            Circle(9.0, 8.0, 3.5),
            Line(&[
                (3.0, 20.0),
                (3.0, 18.0),
                (6.0, 14.5),
                (12.0, 14.5),
                (15.0, 18.0),
                (15.0, 20.0),
            ]),
            Line(&[(16.0, 4.5), (18.5, 6.5), (18.5, 9.5), (16.0, 11.5)]),
            Line(&[(18.0, 14.5), (21.0, 17.0), (21.0, 20.0)]),
        ],
        // Ondes.
        Page::Presence => &[
            Circle(12.0, 17.5, 1.2),
            Line(&[(8.0, 13.5), (10.0, 12.2), (14.0, 12.2), (16.0, 13.5)]),
            Line(&[(5.0, 10.0), (9.0, 7.7), (15.0, 7.7), (19.0, 10.0)]),
            Line(&[(2.5, 6.5), (8.0, 3.5), (16.0, 3.5), (21.5, 6.5)]),
        ],
        // Étincelle.
        Page::Agents => &[Line(&[
            (12.0, 3.0),
            (14.0, 10.0),
            (21.0, 12.0),
            (14.0, 14.0),
            (12.0, 21.0),
            (10.0, 14.0),
            (3.0, 12.0),
            (10.0, 10.0),
            (12.0, 3.0),
        ])],
        // Quatre carrés.
        Page::Extensions => &[
            Line(&[
                (4.0, 4.0),
                (10.0, 4.0),
                (10.0, 10.0),
                (4.0, 10.0),
                (4.0, 4.0),
            ]),
            Line(&[
                (14.0, 4.0),
                (20.0, 4.0),
                (20.0, 10.0),
                (14.0, 10.0),
                (14.0, 4.0),
            ]),
            Line(&[
                (4.0, 14.0),
                (10.0, 14.0),
                (10.0, 20.0),
                (4.0, 20.0),
                (4.0, 14.0),
            ]),
            Circle(17.0, 17.0, 3.2),
        ],
        // Boîtier.
        Page::ThisMac => &[
            Line(&[
                (3.0, 13.0),
                (6.0, 5.0),
                (18.0, 5.0),
                (21.0, 13.0),
                (21.0, 19.0),
                (3.0, 19.0),
                (3.0, 13.0),
                (21.0, 13.0),
            ]),
            Circle(7.0, 16.0, 0.6),
        ],
    }
}

/// Peint l'icône de `page` dans `rect` (carré).
pub fn paint(painter: &Painter, rect: Rect, page: Page, color: Color32) {
    let k = rect.width() / 24.0;
    let at = |(x, y): (f32, f32)| rect.min + Vec2::new(x, y) * k;
    let stroke = Stroke::new(1.75 * k.max(0.75), color);
    for part in parts(page) {
        match part {
            Line(points) => {
                painter.add(Shape::line(points.iter().map(|p| at(*p)).collect(), stroke));
            }
            Circle(x, y, r) => {
                let c = at((*x, *y));
                painter.circle_stroke(pos2(c.x, c.y), r * k, stroke);
            }
        }
    }
}
