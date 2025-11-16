use clap::Parser;
use std::path::Path;
use std::{fs, io, io::Write};

/// Encode a link as a scannable QR code
#[derive(Parser, Debug)]
#[command(name = "qrlink")]
#[command(version = "0.0.3")]
#[command(about = "Encode a link as a scannable QR code", long_about = None)]
#[command(author = "davidk")]
struct Args {
    /// URL (or text) to convert to a QR code
    #[arg(short, long, required_unless_present = "ask")]
    link: Option<String>,

    /// QR code scaling factor. Applies to imagefile output only.
    #[arg(long, default_value = "10")]
    scale: i32,

    /// QR code: The size of the quiet zone/border to apply to the final QR code
    #[arg(long, default_value = "2")]
    quietzone: i32,

    /// The name of the file to save to (e.g. --imagefile qr.png). Formats: [png, jpg, bmp]
    #[arg(long)]
    imagefile: Option<String>,

    /// Emit the QR code as an SVG (to standard output)
    #[arg(long)]
    svg: bool,

    /// Save the QR code to a file (SVG formatted)
    #[arg(long)]
    svgfile: Option<String>,

    /// Ask for URL/link instead of getting it through the command-line
    #[arg(short, long)]
    ask: bool,
}

fn main() {
    let args = Args::parse();

    let link = if args.ask {
        print!("Enter URL to convert: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read URL/link ...");
        input.trim().to_string()
    } else {
        args.link
            .expect("Link is required when --ask is not provided")
    };

    let encoding = match qrlink::encode(Some(&link)) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("There was a problem generating the QR code.\n{}", e);
            return;
        }
    };

    if let Some(file_name) = args.svgfile {
        println!("Generating QR code ..");
        println!("Writing out to SVG file: {} ..", file_name);
        let svg_data = qrlink::make_svg(&encoding);
        fs::write(file_name, svg_data).expect("Unable to write file");
    } else if let Some(image_file) = args.imagefile {
        // Validate that image_file extension supplied is compatible with upstream library export formats
        match Path::new(&image_file).extension() {
            None => {
                eprintln!("Error: No extension found for image file. Try --imagefile [ qr.jpeg | qr.png ] instead.");
                return;
            }
            Some(p) => {
                let ext = p.to_str().unwrap();
                match ext {
                    "png" | "jpeg" | "jpg" => {}
                    _ => {
                        eprintln!("Unrecognized file extension: {}. Try --imagefile [ qr.png | qr.jpeg | qr.jpg ] instead.", ext);
                        return;
                    }
                }
            }
        };

        println!("Generating QR code ..");
        println!(
            "Parameters: scale {} + quiet zone: {} ",
            args.scale, args.quietzone
        );

        let image = qrlink::make_image(&encoding, args.scale, args.quietzone);
        match qrlink::save_image(&image, image_file.clone()) {
            Ok(_) => {
                println!("QR code has been saved to file {}", image_file);
            }
            Err(e) => {
                eprintln!("Error: {:?}", e);
                eprintln!("Unable to write QR image to file in requested format. Supported extensions are .jpeg and .png. Try --imagefile qr.jpeg or --imagefile qr.png");
                let _ = fs::remove_file(image_file);
            }
        };
    } else if args.svg {
        println!("{}", qrlink::make_svg(&encoding));
    } else {
        qrlink::console_qr(&encoding, args.quietzone);
    }
}
