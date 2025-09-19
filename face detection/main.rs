use opencv::{
    core::{Rect, Scalar, Size, Vector},
    imgproc::{cvt_color, equalize_hist, rectangle, COLOR_BGR2GRAY, LINE_8},
    objdetect::CascadeClassifier,
    prelude::*,
    highgui,
    videoio::{VideoCapture, CAP_ANY},
};

fn main() -> opencv::Result<()> {
    let mut cam = VideoCapture::new(0, CAP_ANY)?;
    if !cam.is_opened()? {
        panic!("Could not open default camera");
    }

    let mut face_cascade =
        CascadeClassifier::new("haarcascade_frontalface_default.xml")?;

    highgui::named_window("Face Detection", highgui::WINDOW_AUTOSIZE)?;

    loop {
        let mut frame = Mat::default();
cam.read(&mut frame)?;
if frame.empty() {
    continue;
}

// Convert to grayscale
let mut gray = Mat::default();
cvt_color(&frame, &mut gray, COLOR_BGR2GRAY, 0)?;

// Equalize histogram into a new Mat
let mut gray_eq = Mat::default();
equalize_hist(&gray, &mut gray_eq)?;

// Detect faces
let mut faces = Vector::<Rect>::new();
face_cascade.detect_multi_scale(
    &gray_eq,
    &mut faces,
    1.1,
    4,
    0,
    Size::new(30, 30),
    Size::new(0, 0),
)?;


        for face in faces {
            rectangle(
                &mut frame,
                face,
                Scalar::new(0.0, 255.0, 0.0, 0.0),
                2,
                LINE_8,
                0,
            )?;
        }

        highgui::imshow("Face Detection", &frame)?;
        let key = highgui::wait_key(10)?;
        if key == 27 {
            break;
        }
    }

    Ok(())
}
