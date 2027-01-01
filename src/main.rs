mod imager; 
use imager::App;
fn main() {
    let app = App::new();
    app.create_pdf("test.pdf").unwrap();
    println!("done");
} 
