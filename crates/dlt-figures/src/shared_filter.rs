//! Shift then filter, or filter then shift. The shift is always cyclic. Only the
//! way a filter reads past the ends of the input changes with the padding.

use crate::chart::{Axis, Chart, Column, Mark, Scale, Series};
use crate::{Args, Build, Control, Figure, Kind};

pub static FIGURE: Figure = Figure {
    id: "shift-and-filter",
    title: "Shifting a signal before and after filtering",
    about: "Start with the 16 values 4, 3, 1, 0, 0, 1, 2, 1, 0, 0, 1, 2, 3, 1, 2, 4. \
            A shift moves the values to the right, wrapping around at the end. Each layer \
            replaces every value by half of itself plus a quarter of each neighbour. \
            With circular padding the two ends are neighbours. With zero padding the missing \
            neighbour is zero at every layer. The line shifts the input once and applies all \
            the layers. The dots apply all the layers first and shift the output once. \
            The line joins the values at integer positions.",
    file: file!(),
    controls: &[
        Control {
            name: "shift",
            label: "Shift right by",
            kind: Kind::Range {
                min: 0.0,
                max: 15.0,
                step: 1.0,
            },
            default: 5.0,
        },
        Control {
            name: "padding",
            label: "Padding",
            kind: Kind::Steps(&[("Circular", 0.0), ("Zero", 1.0)]),
            default: 1.0,
        },
        Control {
            name: "layers",
            label: "Layers",
            kind: Kind::Steps(&[("1", 1.0), ("3", 3.0), ("6", 6.0)]),
            default: 1.0,
        },
    ],
    sampled: false,
    build: Build::Code(build),
};

type Signal = [f64; 16];
const INPUT: Signal = [4., 3., 1., 0., 0., 1., 2., 1., 0., 0., 1., 2., 3., 1., 2., 4.];

fn shifted(mut signal: Signal, shift: usize) -> Signal {
    signal.rotate_right(shift);
    signal
}

fn filtered(mut signal: Signal, layers: usize, zero: bool) -> Signal {
    for _ in 0..layers {
        let last = signal.len() - 1;
        signal = std::array::from_fn(|i| {
            let left = if i > 0 {
                signal[i - 1]
            } else if zero {
                0.0
            } else {
                signal[last]
            };
            let right = if i < last {
                signal[i + 1]
            } else if zero {
                0.0
            } else {
                signal[0]
            };
            (left + 2.0 * signal[i] + right) / 4.0
        });
    }
    signal
}

fn build(args: &Args) -> Chart {
    let shift = args.values[0].round() as usize;
    let zero = args.values[1] == 1.0;
    let layers = args.values[2] as usize;
    let input = shifted(INPUT, shift);
    let line = filtered(input, layers, zero);
    let dots = shifted(filtered(INPUT, layers, zero), shift);
    let series = |name: &str, values: Signal, mark, slot| Series {
        name: name.to_string(),
        slot,
        mark,
        curve: values.iter().enumerate().map(|(i, &v)| (i as f64, v)).collect(),
        base: if mark == Mark::Area { vec![0.0; values.len()] } else { Vec::new() },
        values: values.into_iter().map(Some).collect(),
        label: None,
    };
    // All weights are powers of two, so these small examples can be compared exactly.
    let different = line.iter().zip(&dots).filter(|(a, b)| a != b).count();
    Chart {
        x: Axis {
            title: "Position".to_string(),
            min: -0.4,
            max: 15.4,
            scale: Scale::Linear,
            ticks: vec![0., 3., 6., 9., 12., 15.],
        },
        y: Axis {
            title: "Value".to_string(),
            min: -0.15,
            max: 4.25,
            scale: Scale::Linear,
            ticks: vec![0., 1., 2., 3., 4.],
        },
        lead: vec!["Position".to_string()],
        columns: (0..INPUT.len())
            .map(|i| Column {
                x: i as f64,
                cells: vec![i.to_string()],
            })
            .collect(),
        series: vec![
            series("Shifted input", input, Mark::Area, 0),
            series("Shift then filter", line, Mark::Line, 1),
            series("Filter then shift", dots, Mark::Dots, 2),
        ],
        rules: Vec::new(),
        alt: if different == 0 {
            "The two orders give equal outputs at all 16 positions. Every dot lies on the line.".to_string()
        } else {
            format!("The two orders give different outputs at {different} of the 16 positions. The dots there lie off the line.")
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cyclic_shifts_commute_with_every_stack_of_circular_filters() {
        // The identity in Cohen and Welling (2016), Eq. (8), on a periodic signal.
        for layers in [1, 3, 6] {
            let output = filtered(INPUT, layers, false);
            assert_eq!(output.iter().sum::<f64>(), INPUT.iter().sum::<f64>());
            for shift in 0..INPUT.len() {
                assert_eq!(filtered(shifted(INPUT, shift), layers, false), shifted(output, shift));
            }
        }
    }

    #[test]
    fn zero_padding_separates_the_two_orders_at_the_boundary() {
        let args = FIGURE.args(&[("layers", "0")]).unwrap();
        let chart = build(&args);
        // The old first sample is now at position 5. Filtering before the shift
        // loses a quarter of the last sample, which was 4.
        assert_eq!(chart.series[1].values[5], Some(3.75));
        assert_eq!(chart.series[2].values[5], Some(2.75));
        let changed: Vec<_> = (0..INPUT.len())
            .filter(|&i| chart.series[1].values[i] != chart.series[2].values[i])
            .collect();
        assert_eq!(changed, [0, 4, 5, 15]);
        assert_eq!(chart.series[0].values[5], Some(INPUT[0]));
    }
}
