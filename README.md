# caustic

***caustic*** provides a minimalist yet useful **ray-tracing** (or rather **path-tracing**) API for further Rust or C graphics-oriented projects.

This repo is quite straightforwardly an implementation of the *Ray-tracing in One Week End* series' first opus, for the sake of teaching me the basics of graphics notions.

*Further documentation will be handed out soon*


## Visuals

### Images

Images in **caustic** are serialized into the *PPM* format for easy encode-decode operations, which this file doesn't explore in depth. I suggest reading [the official Wikipedia article on PPM format](https://en.wikipedia.org/wiki/Portable_pixmap) for further details, some of which I mark down here for mere self-remembrance. Most importantly is that *PPM* uses RGB channels, unlike its *PBM* and *PGM* variants, which are differentiated by a plain magic number beginning of file.

*PPM* is **NOT** compressed, making it a very simple, but bulky type to play around with.

*Further documentation will be handed out soon*

### Antialiasing

Antialiasing is achieved in *caustic* in adopting a rather simple model: sampling the square region centered at the pixel that extends halfway to each of the four neighboring pixels. This is not the optimal approach, but it is the most straight-forward.