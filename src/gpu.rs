//! Which graphics card draws her. Without a choice the system decides, which
//! favors the card driving the screen or the one using the least power.
use crate::strings::Language;
use std::{fmt, str::FromStr};

pub const LABEL: &str = "GPU";

/// A card's PCI IDs. They stay the same across launches and driver updates.
/// Two identical cards share them, but their menu items would look alike too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gpu {
    vendor: u32,
    device: u32,
}

impl Gpu {
    pub fn of(info: &wgpu::AdapterInfo) -> Self {
        Self {
            vendor: info.vendor,
            device: info.device,
        }
    }
}

impl fmt::Display for Gpu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04x}:{:04x}", self.vendor, self.device)
    }
}

impl FromStr for Gpu {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (vendor, device) = text.split_once(':').unwrap_or_default();
        Ok(Self {
            vendor: u32::from_str_radix(vendor, 16)?,
            device: u32::from_str_radix(device, 16)?,
        })
    }
}

/// A menu item. `None` leaves the choice to the system.
pub type Choice = (Option<Gpu>, String);

/// Everything a menu can offer. With fewer than two cards there is no choice.
pub fn choices(cards: &[wgpu::AdapterInfo], language: Language) -> Vec<Choice> {
    let text = language.strings();
    let mut choices: Vec<Choice> = vec![(None, text.automatic.into())];
    for info in cards {
        let id = Some(Gpu::of(info));
        if choices.iter().any(|(known, _)| *known == id) {
            continue;
        }
        // Mesa adds the chip's code name in parentheses.
        let name = info.name.split(" (").next().unwrap_or_default().trim();
        let name = if info.device_type == wgpu::DeviceType::IntegratedGpu {
            format!("{name} ({})", text.integrated)
        } else {
            name.into()
        };
        choices.push((id, name));
    }
    if choices.len() < 3 {
        choices.clear();
    }
    choices
}

/// The item to check. A card that has been taken out leaves it to the system.
pub fn current(choices: &[Choice], gpu: Option<Gpu>) -> Option<Gpu> {
    gpu.filter(|_| choices.iter().any(|(id, _)| *id == gpu))
}

/// The real cards that can show her in this window.
pub fn cards(instance: &wgpu::Instance, surface: &wgpu::Surface<'_>) -> Vec<wgpu::Adapter> {
    instance
        .enumerate_adapters(wgpu::Backends::PRIMARY)
        .into_iter()
        .filter(|card| {
            card.get_info().device_type != wgpu::DeviceType::Cpu
                && card.is_surface_supported(surface)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, vendor: u32, device_type: wgpu::DeviceType) -> wgpu::AdapterInfo {
        wgpu::AdapterInfo {
            name: name.into(),
            vendor,
            device: 0x2c02,
            device_type,
            driver: String::new(),
            driver_info: String::new(),
            backend: wgpu::Backend::Vulkan,
        }
    }

    #[test]
    fn ids_survive_a_round_trip_and_reject_nonsense() {
        let gpu = Gpu {
            vendor: 0x10de,
            device: 0x2c,
        };
        assert_eq!(gpu.to_string(), "10de:002c");
        assert_eq!("10de:002c".parse(), Ok(gpu));
        for text in ["", ":", "10de", "10de:", "x:y", "10de:2c:1"] {
            assert!(text.parse::<Gpu>().is_err(), "{text}");
        }
    }

    #[test]
    fn a_menu_needs_two_different_cards() {
        use wgpu::DeviceType::*;
        let big = card("NVIDIA GeForce RTX 5080", 0x10de, DiscreteGpu);
        let small = card("AMD Radeon 610M (RADV RAPHAEL)", 0x1002, IntegratedGpu);
        assert!(choices(&[], Language::English).is_empty());
        // The same card can appear once for each graphics API.
        assert!(choices(&[big.clone(), big.clone()], Language::English).is_empty());
        let menu = choices(&[big.clone(), small.clone()], Language::English);
        let labels: Vec<_> = menu.iter().map(|(_, label)| label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Automatic",
                "NVIDIA GeForce RTX 5080",
                "AMD Radeon 610M (integrated)"
            ]
        );
        assert_eq!(current(&menu, Some(Gpu::of(&big))), Some(Gpu::of(&big)));
        let gone = Gpu::of(&card("Arc", 0x8086, DiscreteGpu));
        assert_eq!(current(&menu, Some(gone)), None);
    }
}
