use printpdf::image_crate::{self, DynamicImage, GenericImageView};
use printpdf::*;
use std::fs::File;
use std::io::BufWriter;
use std::rc::Rc;

const A4_W: f32 = 595.28; // points
const A4_H: f32 = 841.89;

pub struct App{
    rows: u32,
    cols: u32,
    margin: f32,
    gap: f32,
    images: Vec<Rc<DynamicImage>>,
    history: Vec<(Vec<Rc<DynamicImage>>, Option<usize>)>,
    selected: Option<usize>,
}

fn fit(w : f32 , h : f32 , box_w : f32, box_h: f32) -> (f32, f32) {
    // size that fits inside the box and keeps the aspect ratio
    let ratio = w / h;
    if ratio > box_w / box_h{
        (box_w, box_w / ratio)
    } else {
        (box_h * ratio, box_h)
    }
}

impl App { 
    fn boxes(&self, page_w : f32, page_h : f32, scale : f32) -> Vec<(f32,f32,f32,f32)>{
        let rows = self.rows.max(1);
        let cols = self.cols.max(1);

        let margin = (self.margin * scale);
        let gap = (self.gap * scale);

        let w = (page_w - 2.0 * margin - (cols as f32 - 1.0) * gap) / cols as f32;
        let h = (page_h - 2.0 * margin - (rows as f32 - 1.0) * gap) / rows as f32;

        let mut slots = Vec::new();

        for r in 0..rows{
            for c in 0..cols{
                let x = margin + c as f32 * (w+gap);
                let y = margin + r as f32 * (h+gap);
                slots.push((x,y,w,h));
            }
        }
        slots // return
    }

    pub fn new() -> Self {
        Self {
            rows: 8,
            cols: 2,
            margin: 20.0,
            gap: 10.0,
            images: Vec::new(),
            history: Vec::new(),
            selected: None,
        }
    }

    pub fn create_pdf(&self, filename : &str) -> Result<(), Box<dyn std::error::Error>>{
        let (pdf,page, layer) = PdfDocument::new("Quick Print", Mm(210.0), Mm(297.0), "Layer 1");

        let slots = self.boxes(595.28, 841.89, 1.0); // width:  210 / 25.4 × 72 = 595.28 height: 297 / 25.4 × 72 = 841.89
        let mut current = pdf.get_page(page).get_layer(layer); // gets the actual ID page

        for(i, image) in self.images.iter().enumerate(){
            if i > 0 && i % slots.len() == 0 {
                let (p, l) = pdf.add_page(Mm(210.0), Mm(297.0), "Layer 1");
                current = pdf.get_page(p).get_layer(l);
            }   
            let (x,y,w,h) = slots[i % slots.len()]; 
            let (iw, ih) = image.dimensions(); //image w & h
            let(dw,dh) = fit(iw as f32, ih as f32, w, h); // draw w & h

            Image::from_dynamic_image(image).add_to_layer(
                current.clone(),
                ImageTransform {
                    translate_x: Some(Pt(x + (w - dw) / 2.0).into()),
                    translate_y: Some(Pt(A4_H - y - h + (h - dh) / 2.0).into()),
                    scale_x: Some(dw / iw as f32),
                    scale_y: Some(dh / ih as f32),
                    dpi: Some(72.0),
                    ..Default::default()
                },
            );

        }

        pdf.save(&mut BufWriter::new(File::create(filename)?))?;
        Ok(())
    }

    fn save_state(&mut self) {
        self.history.push((self.images.clone(), self.selected))
    }

    fn undo(&mut self){
        if let Some((images, selected)) = self.history.pop(){
            self.images = images;
            self.selected = selected;
        }
    }

    fn append_images(&mut self, new_images: Vec<DynamicImage>){
        if !new_images.is_empty(){
            self.save_state();
            self.images.extend(new_images.into_iter().map(Rc::new));
            self.selected = Some(self.images.len() - 1);
        }
    }   

    fn delete_selected(&mut self){
        let Some(i) = self.selected else { return; };
        self.save_state();
        self.images.remove(i);

        if self.images.is_empty() {
            self.selected = None;
        } else {
            self.selected = Some(i.min(self.images.len() - 1))
        }
    }

    fn clear_images(&mut self){
        if !self.images.is_empty() {
            self.save_state();
            self.images.clear();
            self.selected = None;
        }
    }

    fn page_geometry(&self, canvas_w: f32, canvas_h: f32) -> (f32, f32, f32, f32, f32) {
        let scale = ((canvas_w - 40.0) / A4_W).min((canvas_h - 40.0) / A4_H);
        let (pw, ph) = (A4_W * scale, A4_H * scale);
        ((canvas_w - pw) / 2.0, (canvas_h - ph) / 2.0, pw, ph, scale)
    }

}

