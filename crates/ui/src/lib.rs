//! najm's toolkit. A frame is: build a tree of elements from the state, lay it out, paint what changed.
//! Nothing runs between frames, and there is no next frame unless something moves or somebody acts.

pub mod anim;
pub mod effect;
pub mod el;
pub mod gl;
pub mod images;
pub mod input;
pub mod liquid;
pub mod paint;
pub mod shapes;
pub mod text;
pub mod video;
pub mod window;
