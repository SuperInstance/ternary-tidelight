# Changelog

## 0.2.0

- Period detection compares observations by tick, so gappy data no longer yields a period of 1; predictions change.
- `LightCycle::new(0, ..)`, a zero sync interval, huge ticks and out-of-range slack bounds no longer panic.
