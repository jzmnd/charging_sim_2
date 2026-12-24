use crate::errors::SamplerError;
use rand::Rng;
use rand_distr::{Beta, Distribution};

const MAX_SAMPLE_ATTEMPTS: usize = 10_000;

///
/// Sampler for vehicle start and target SOCs.
///
#[derive(Debug)]
pub struct SocSampler {
    beta_start: Beta<f64>,
    beta_target: Beta<f64>,
}

impl SocSampler {
    ///
    /// Create a new SOC sampler.
    ///
    pub fn new(
        avg_start_soc: f64,
        avg_target_soc: f64,
        kappa_start: f64,
        kappa_target: f64,
    ) -> Result<Self, SamplerError> {
        Ok(Self {
            beta_start: Self::beta_from_mean_kappa(avg_start_soc, kappa_start)?,
            beta_target: Self::beta_from_mean_kappa(avg_target_soc, kappa_target)?,
        })
    }

    ///
    /// Get a Beta distribution given a mean and kappa.
    ///
    fn beta_from_mean_kappa(mean: f64, kappa: f64) -> Result<Beta<f64>, SamplerError> {
        let alpha = mean * kappa;
        let beta = (1.0 - mean) * kappa;

        Beta::new(alpha, beta).map_err(|e| SamplerError::InvalidParameter(e.to_string()))
    }

    ///
    /// Return a `(start, target)` SOC pair, sampling from a beta distribution
    /// whichever of the two is not given so that the target is always greater
    /// than the start.
    ///
    /// Errors if a given SOC is outside [0, 1], if both are given with
    /// `start >= target`, or if no suitable value is drawn within
    /// `MAX_SAMPLE_ATTEMPTS`.
    ///
    pub fn sample<R: Rng + ?Sized>(
        &self,
        rng: &mut R,
        soc_start: Option<f64>,
        soc_target: Option<f64>,
    ) -> Result<(f64, f64), SamplerError> {
        Self::check_soc("soc_start", soc_start)?;
        Self::check_soc("soc_target", soc_target)?;

        match (soc_start, soc_target) {
            (Some(start), Some(target)) if start < target => Ok((start, target)),
            (Some(start), Some(target)) => Err(SamplerError::InvalidParameter(format!(
                "soc_start ({start}) must be less than soc_target ({target})"
            ))),
            (None, Some(target)) => {
                let start = Self::sample_until(&self.beta_start, rng, |start| start < target)
                    .ok_or_else(|| {
                        SamplerError::InvalidParameter(format!(
                            "could not sample a soc_start below soc_target ({target})"
                        ))
                    })?;
                Ok((start, target))
            }
            (start, None) => {
                let start = start.unwrap_or_else(|| self.beta_start.sample(rng));
                let target = Self::sample_until(&self.beta_target, rng, |target| target > start)
                    .ok_or_else(|| {
                        SamplerError::InvalidParameter(format!(
                            "could not sample a soc_target above soc_start ({start})"
                        ))
                    })?;
                Ok((start, target))
            }
        }
    }

    fn check_soc(name: &str, soc: Option<f64>) -> Result<(), SamplerError> {
        match soc {
            Some(v) if !(0.0..=1.0).contains(&v) => Err(SamplerError::InvalidParameter(format!(
                "{name} must be between 0 and 1, got {v}"
            ))),
            _ => Ok(()),
        }
    }

    fn sample_until<R: Rng + ?Sized>(
        distribution: &Beta<f64>,
        rng: &mut R,
        accept: impl Fn(f64) -> bool,
    ) -> Option<f64> {
        (0..MAX_SAMPLE_ATTEMPTS)
            .map(|_| distribution.sample(rng))
            .find(|&soc| accept(soc))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_approx_eq::assert_approx_eq;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn test_soc_sampler() {
        let mut rng = StdRng::seed_from_u64(42);
        let sampler = SocSampler::new(0.2, 0.8, 9.0, 12.0).unwrap();
        let (start_soc, end_soc) = sampler.sample(&mut rng, None, None).unwrap();
        assert_approx_eq!(start_soc, 0.21116744878758403);
        assert_approx_eq!(end_soc, 0.7470459768047447);
    }

    #[test]
    fn test_soc_sampler_close() {
        let mut rng = StdRng::seed_from_u64(42);
        let sampler = SocSampler::new(0.45, 0.45, 9.0, 12.0).unwrap();
        let (start_soc, end_soc) = sampler.sample(&mut rng, None, None).unwrap();
        assert_approx_eq!(start_soc, 0.46251520872968643);
        assert_approx_eq!(end_soc, 0.5073381792715856);
    }

    #[test]
    fn test_soc_sampler_error() {
        let sampler = SocSampler::new(0.2, 0.8, -9.0, 12.0).unwrap_err();
        assert!(matches!(sampler, SamplerError::InvalidParameter(_)));
    }

    #[test]
    fn test_soc_sampler_samples_around_fixed_value() {
        let mut rng = StdRng::seed_from_u64(42);
        let sampler = SocSampler::new(0.2, 0.8, 8.0, 14.0).unwrap();
        for _ in 0..100 {
            let (start, target) = sampler.sample(&mut rng, Some(0.95), None).unwrap();
            assert_eq!(start, 0.95);
            assert!(target > 0.95 && target <= 1.0);

            let (start, target) = sampler.sample(&mut rng, None, Some(0.1)).unwrap();
            assert_eq!(target, 0.1);
            assert!((0.0..0.1).contains(&start));
        }
    }

    #[test]
    fn test_soc_sampler_keeps_both_fixed_values() {
        let mut rng = StdRng::seed_from_u64(42);
        let sampler = SocSampler::new(0.2, 0.8, 8.0, 14.0).unwrap();
        let socs = sampler.sample(&mut rng, Some(0.0), Some(1.0)).unwrap();
        assert_eq!(socs, (0.0, 1.0));
    }

    #[test]
    fn test_soc_sampler_rejects_invalid_fixed_values() {
        let mut rng = StdRng::seed_from_u64(42);
        let sampler = SocSampler::new(0.2, 0.8, 8.0, 14.0).unwrap();
        for (start, target) in [
            (Some(-0.1), None),
            (None, Some(80.0)),
            (Some(f64::NAN), None),
            (Some(0.8), Some(0.2)),
            (Some(0.5), Some(0.5)),
        ] {
            let result = sampler.sample(&mut rng, start, target);
            assert!(result.is_err(), "{start:?}, {target:?}");
        }
    }

    #[test]
    fn test_soc_sampler_gives_up_when_no_value_fits() {
        let mut rng = StdRng::seed_from_u64(42);
        let sampler = SocSampler::new(0.2, 0.8, 8.0, 14.0).unwrap();
        assert!(sampler.sample(&mut rng, Some(1.0), None).is_err());
        assert!(sampler.sample(&mut rng, None, Some(0.0)).is_err());

        let inverted = SocSampler::new(0.95, 0.05, 1000.0, 1000.0).unwrap();
        assert!(inverted.sample(&mut rng, None, None).is_err());
    }
}
