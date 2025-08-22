//! Signature characteristics for drones

/// Signature characteristics of a drone across different detection domains
#[derive(Debug, Clone)]
pub struct Signature {
    /// Radar cross section (RCS) in square meters
    pub radar_cross_section: f64,

    /// Infrared signature level (0-100, higher = more detectable)
    pub infrared_signature: u8,

    /// Visual signature level (0-100, higher = more detectable)
    pub visual_signature: u8,

    /// Acoustic signature level (0-100, higher = more detectable)
    pub acoustic_signature: u8,

    /// Electromagnetic signature level (0-100, higher = more detectable)
    pub electromagnetic_signature: u8,

    /// Frequency bands where drone is most detectable
    pub detection_bands: Vec<FrequencyBand>,
}

/// Frequency bands for detection
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrequencyBand {
    /// Very High Frequency (30-300 MHz)
    VHF,

    /// Ultra High Frequency (300 MHz - 3 GHz)
    UHF,

    /// L Band (1-2 GHz)
    LBand,

    /// S Band (2-4 GHz)
    SBand,

    /// C Band (4-8 GHz)
    CBand,

    /// X Band (8-12 GHz)
    XBand,

    /// Ku Band (12-18 GHz)
    KuBand,

    /// K Band (18-27 GHz)
    KBand,

    /// Ka Band (27-40 GHz)
    KaBand,

    /// Millimeter Wave (30-300 GHz)
    MillimeterWave,
}

impl Signature {
    /// Create a new signature specification
    pub fn new(
        radar_cross_section: f64,
        infrared_signature: u8,
        visual_signature: u8,
        acoustic_signature: u8,
        electromagnetic_signature: u8,
    ) -> Self {
        Self {
            radar_cross_section,
            infrared_signature,
            visual_signature,
            acoustic_signature,
            electromagnetic_signature,
            detection_bands: Vec::new(),
        }
    }

    /// Add a detection band
    pub fn with_detection_band(mut self, band: FrequencyBand) -> Self {
        self.detection_bands.push(band);
        self
    }

    /// Add multiple detection bands
    pub fn with_detection_bands(mut self, bands: Vec<FrequencyBand>) -> Self {
        self.detection_bands.extend(bands);
        self
    }

    /// Calculate overall detectability score (0-100, higher = more detectable)
    pub fn detectability_score(&self) -> u8 {
        let radar_score = if self.radar_cross_section > 0.0 {
            (self.radar_cross_section.log10() * 10.0 + 50.0).clamp(0.0, 100.0) as u8
        } else {
            0
        };

        let avg_signature = (self.infrared_signature as f64 +
                           self.visual_signature as f64 +
                           self.acoustic_signature as f64 +
                           self.electromagnetic_signature as f64) / 4.0;

        ((radar_score as f64 * 0.4 + avg_signature * 0.6) as u8).min(100)
    }

    /// Check if drone has low observability
    pub fn is_low_observable(&self) -> bool {
        self.detectability_score() < 30
    }

    /// Check if drone is stealthy
    pub fn is_stealthy(&self) -> bool {
        self.detectability_score() < 20
    }

    /// Get the most detectable signature domain
    pub fn most_detectable_domain(&self) -> &'static str {
        let signatures = [
            ("Radar", if self.radar_cross_section > 0.0 {
                (self.radar_cross_section.log10() * 10.0 + 50.0).clamp(0.0, 100.0) as u8
            } else { 0 }),
            ("Infrared", self.infrared_signature),
            ("Visual", self.visual_signature),
            ("Acoustic", self.acoustic_signature),
            ("Electromagnetic", self.electromagnetic_signature),
        ];

        signatures.iter()
            .max_by_key(|(_, score)| *score)
            .map(|(domain, _)| *domain)
            .unwrap_or("Unknown")
    }

    /// Check if drone is detectable in specific frequency band
    pub fn detectable_in_band(&self, band: &FrequencyBand) -> bool {
        self.detection_bands.contains(band)
    }
}

impl Default for Signature {
    fn default() -> Self {
        Self::new(
            1.0,  // 1 m² RCS
            50,   // Medium IR signature
            60,   // Medium-high visual signature
            40,   // Medium-low acoustic signature
            30,   // Low EM signature
        ).with_detection_bands(vec![
            FrequencyBand::XBand,
            FrequencyBand::SBand,
        ])
    }
}