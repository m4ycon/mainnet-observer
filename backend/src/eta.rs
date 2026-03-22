use std::time::Duration;

pub fn estimate_remaining_time_ema50(
    previous_ema_seconds_per_block: Option<f64>,
    newly_written_blocks: usize,
    batch_elapsed: Duration,
    total_blocks: usize,
    written_blocks: usize,
) -> (Option<f64>, Option<Duration>) {
    if newly_written_blocks == 0 || written_blocks >= total_blocks {
        return (previous_ema_seconds_per_block, None);
    }

    let sample_seconds_per_block = batch_elapsed.as_secs_f64() / newly_written_blocks as f64;
    if !sample_seconds_per_block.is_finite() {
        return (previous_ema_seconds_per_block, None);
    }

    let period = 50.0;
    let alpha = 2.0 / (period + 1.0);
    let ema_seconds_per_block = match previous_ema_seconds_per_block {
        Some(previous) => alpha * sample_seconds_per_block + (1.0 - alpha) * previous,
        None => sample_seconds_per_block,
    };

    let remaining_blocks = (total_blocks - written_blocks) as f64;
    let remaining_seconds = ema_seconds_per_block * remaining_blocks;
    if !remaining_seconds.is_finite() || remaining_seconds < 0.0 {
        return (Some(ema_seconds_per_block), None);
    }

    (
        Some(ema_seconds_per_block),
        Some(Duration::from_secs_f64(remaining_seconds)),
    )
}

pub fn format_duration(duration: Duration) -> String {
    let total_seconds = duration.as_secs();
    let days = total_seconds / 86_400;
    let hours = (total_seconds % 86_400) / 3_600;
    let minutes = (total_seconds % 3_600) / 60;
    let seconds = total_seconds % 60;

    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{}d", days));
    }
    if hours > 0 {
        parts.push(format!("{}h", hours));
    }
    if minutes > 0 {
        parts.push(format!("{}m", minutes));
    }
    if seconds > 0 || parts.is_empty() {
        parts.push(format!("{}s", seconds));
    }

    parts.join("")
}
