//! Optional contracts for preparing views, placing them and exporting scenes.

mod annotation;
mod export;
mod layout;
mod raster;
mod rich_text;
mod scene;
mod text;
mod theme;
mod view;

pub use annotation::{
    annotate, annotate_measured, annotate_measured_avoiding, annotate_with_note_anchors,
    annotate_with_placed_notes, link_object, note_height, paint_aligned_link, paint_link,
    AnnotationLabel, NoteAnchor, NoteTarget, PlacedNote,
};
pub use export::{Artifact, ExportError, ExportOptions, Exporter};
pub use layout::{
    LayoutCapabilities, LayoutEngine, LayoutIssue, LayoutOptions, LayoutOutput, Strength,
};
pub use raster::{Alpha, PixelFormat, Pixels, Rasterizer};
pub use rich_text::{FragmentPaint, RichFragment};
pub use scene::{Color, Item, Line, Paint, PathCommand, PathFill, Point, Rect, Scene, Size};
pub use text::{Font, MeasuredText, TextLine};
pub use theme::LightTheme;
pub use view::{OccurrenceId, Presenter};
