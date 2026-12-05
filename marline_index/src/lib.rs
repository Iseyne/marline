//! A sketch-based similarity search index.
//!
//! `marline_index` provides data structures and algorithms for building
//! key-value indexes that support nearest-neighbor search via sketches.
//! A sketch is a compact, fixed-size representation of an item's content
//! that preserves similarity information.
//!
//! # Overview
//!
//! - [`sketch`]: Defines the [`Sketch`] trait and [`FixedSketch<F, N>`]
//!   implementation for representing fixed-size feature sets.
//! - [`index`]: Contains the [`SketchIndexApi`] trait and the
//!   [`InvertedSketchIndex`] implementation.
//! - [`heuristic_index`]: Contains the [`HeuristicInvertedSketchIndex`] with
//!   heuristic search support.
//!
//! [`Sketch`]: sketch::Sketch
//! [`FixedSketch<F, N>`]: sketch::FixedSketch
//! [`SketchIndexApi`]: index::SketchIndexApi
//! [`InvertedSketchIndex`]: index::InvertedSketchIndex
//! [`HeuristicInvertedSketchIndex`]: heuristic_index::HeuristicInvertedSketchIndex

#![doc = include_str!("../README.md")]

pub mod heuristic_index;
pub mod index;
pub mod simple_storage;
pub mod sketch;
