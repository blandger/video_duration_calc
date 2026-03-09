## CLI utility for calculating audio + video content duration

Simple utility for calculation video and audio content duration in folder and sub-folders by specified path.

### Running

#### Run with info-logs (default)

`cargo run -- --dir ./video`

`./video_duration_calc --dir ./video`

#### Scan result

    ========================================
    Media Duration Summary
    ========================================
    Video files: 127 (52 hours 46 minutes 7 seconds)
    Audio files: 4 (8 hours 59 minutes 12 seconds)
    ----------------------------------------
    Total files: 131
    Total duration: 61 hours 45 minutes 19 seconds
    Errors: 0
    ========================================


