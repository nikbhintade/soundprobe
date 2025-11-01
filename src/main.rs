use clap::Parser;
use cpal::traits::{DeviceTrait, HostTrait};
use inquire::Select;

#[derive(Parser)]
#[command(name = "Soundprobe")]
#[command(about = "A tool to record your audio devices (both mics & speakers)")]
struct Cli {
    /// Use defaults without prompting
    #[arg(long)]
    defaults_only: bool,
}

fn main() {
    let cli = Cli::parse();
    let host = cpal::default_host();

    // collect input devices into vec
    let input_devices = host
        .input_devices()
        .map(|d| d.collect())
        .unwrap_or_else(|_| Vec::new());

    // collect output devices into vec
    let output_devices = host
        .output_devices()
        .map(|d| d.collect())
        .unwrap_or_else(|_| Vec::new());

    // list input & output devices when user passes --defaults-only flag
    if cli.defaults_only {
        // print default input device
        match host.default_input_device() {
            Some(dev) => println!(
                "Inuput device name: {}",
                dev.name().unwrap_or("Unknown".to_string())
            ),
            None => println!("    No input device available"),
        }

        match host.default_output_device() {
            Some(dev) => println!(
                "Output device name: {}",
                dev.name().unwrap_or("Unknown".to_string())
            ),
            None => println!("   No output device available"),
        }
    }

    let selected_input = if !input_devices.is_empty() {
        let options: Vec<String> = input_devices
            .iter()
            .map(|d| d.name().unwrap_or("Unknown".to_string()))
            .collect();

        let choice = Select::new("Select output device:", options)
            .prompt()
            .unwrap();

        let selected = input_devices
            .iter()
            .find(|d| d.name().unwrap_or("Unknown".to_string()) == choice)
            .unwrap()
            .clone();

        Some(selected)
    } else {
        println!("No output devices available");
        return;
    };

    let selected_output = if !output_devices.is_empty() {
        let options: Vec<String> = output_devices
            .iter()
            .map(|d| d.name().unwrap_or("Unknown".to_string()))
            .collect();

        let choice = Select::new("Select output device:", options)
            .prompt()
            .unwrap();

        let selected = output_devices
            .iter()
            .find(|d| d.name().unwrap_or("Unknown".to_string()) == choice)
            .unwrap()
            .clone();

        Some(selected)
    } else {
        println!("No output devices available");
        return;
    };

    println!(
        "Selected input device: {}",
        selected_input.unwrap().name().unwrap()
    );
    println!(
        "Selected output device: {}",
        selected_output.unwrap().name().unwrap()
    );
}
