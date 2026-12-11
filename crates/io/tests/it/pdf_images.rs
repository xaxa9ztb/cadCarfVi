//! Raster images in PDF plots: a loaded image is painted (an image drawn with `Do`), once per
//! picture however often it is drawn; one without pixels is its crossed-out frame only.

use std::sync::Arc;

use cadcraft_doc::{Common, Drawing, EntityKind, Image, Raster, Space};
use cadcraft_geom::{Vec2, Vec3};
use cadcraft_io::PdfOptions;
use cadcraft_io::pdf::pdf;

use crate::pdf_read;

fn drawing(loaded: bool) -> Drawing {
    let mut d = Drawing::new_metric();
    for x in [0.0, 50.0] {
        let i = Image {
            insert: Vec3::new(x, 0.0, 0.0),
            u: Vec3::new(20.0, 0.0, 0.0),
            v: Vec3::new(0.0, 20.0, 0.0),
            size: Vec2::new(2.0, 2.0),
            path: "map.png".into(),
            ..Image::default()
        };
        d.add(&Space::Model, Common::default(), EntityKind::Image(i)).unwrap();
    }
    if loaded {
        d.rasters.insert(
            "map.png",
            Arc::new(Raster::new(2, 2, [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 128]].concat()).unwrap()),
        );
    }
    d
}

fn painted(d: &Drawing) -> usize {
    let bytes = pdf(d, &Space::Model, &PdfOptions::default()).unwrap();
    let doc = pdf_read::read(&bytes);
    doc.pages.iter().map(|p| pdf_read::ops(&p.content).iter().filter(|o| o.op == "Do").count()).sum()
}

#[test]
fn loaded_images_are_painted_into_the_pdf() {
    assert_eq!(painted(&drawing(false)), 0);
    assert_eq!(painted(&drawing(true)), 2);
    // The one picture is stored once.
    let bytes = pdf(&drawing(true), &Space::Model, &PdfOptions::default()).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert_eq!(text.matches("/Subtype /Image").count() + text.matches("/Subtype/Image").count(), 2, "the picture and its alpha mask");
}
