//! The shim is the new crate: its types are the same types.
use weirdnet_audio_stream::{Frame, Publisher, StreamInfo};

fn takes_new(_: &weirdnet_streaming::Publisher) {}

#[test]
fn the_old_names_are_the_new_types() {
    let p: Publisher = Publisher::new(StreamInfo::pcm_f32("s", "S", 48_000, 2));
    takes_new(&p);
    let f: weirdnet_streaming::Frame = Frame::pcm_f32(0, 0, 2, &[0.0; 4]);
    assert_eq!(f.seq, 0);
    let _ = weirdnet_audio_stream::transport::Transport::Stop { at_ns: 0, master_ns: 0 };
}
