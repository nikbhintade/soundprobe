use cpal::traits::{DeviceTrait, HostTrait};

fn main() {
    // Get the default host (cross-platform)
    let host = cpal::default_host();

    // Get all input devices (microphones)
    println!("🎙️  Input Devices (Microphones):");
    for device in host.input_devices().unwrap() {
        println!("- {}", device.name().unwrap_or_else(|_| "Unknown Device".into()));
    }

    // Get all output devices (speakers/headphones)
    println!("\n🔊 Output Devices (Speakers):");
    for device in host.output_devices().unwrap() {
        println!("- {}", device.name().unwrap_or_else(|_| "Unknown Device".into()));
    }

    // Get and print default devices
    if let Some(default_input) = host.default_input_device() {
        println!("\n🎤 Default Input Device: {}", default_input.name().unwrap_or_else(|_| "Unknown".into()));
    } else {
        println!("\n⚠️ No default input device found");
    }

    if let Some(default_output) = host.default_output_device() {
        println!("🔈 Default Output Device: {}", default_output.name().unwrap_or_else(|_| "Unknown".into()));
    } else {
        println!("⚠️ No default output device found");
    }
}
