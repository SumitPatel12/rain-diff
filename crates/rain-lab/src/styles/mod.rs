//! Diagram styles in playground order. Each style has its own module.

mod beats;
mod bend;
mod flowchart;
mod icicle;
mod lineage;
pub mod paint;
mod tour;
mod tour_map;

use crate::style::Style;

pub(crate) static ALL: &[&dyn Style] = &[&tour::Tour, &flowchart::Flowchart, &lineage::Lineage, &icicle::Icicle];

#[cfg(test)]
pub(crate) use lineage::Flow;
