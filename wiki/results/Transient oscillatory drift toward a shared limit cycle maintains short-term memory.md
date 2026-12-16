---
type: result
summary: On a delayed frequency-comparison task, trained recurrent networks keep the first signal's frequency in the amplitude of a transient oscillation that drifts slowly toward a shared limit cycle.
rigor: empirical
provenance: published
source: "[[ichikawa2021short]]"
locator: "Sections III.1 and IV"
assumes: ["[[Recurrent network (definition)]]", "[[Frequency comparison task]]", "[[Adam]]", "[[L2 regularization (definition)]]"]
architectures: ["[[Recurrent networks]]"]
uses: ["[[Fixed point]]"]
review: draft
---

On the [[Frequency comparison task]], trained recurrent networks of [[ichikawa2021short]] keep the frequency of the first signal through the delay in the amplitude of a transient oscillation rather than in a stationary attractor. After the first signal the activity is attracted to a low-dimensional manifold at which a limit cycle lies, passes near a few slow points acting as pseudo-saddles, and then oscillates with slowly increasing amplitude toward a limit cycle that is independent of the first signal's frequency. The amplitude encodes the frequency and the slow approach toward the shared limit cycle keeps the memory long enough for the comparison; convergence to the limit cycle erases it ([[ichikawa2021short]], Sections III.1-III.2 and IV).

```quote
It can now be confirmed that the first signal was memorized by transient dynamics rather than by the attractor.
[...]
As shown in Fig.3a, when the delay period was prolonged, the neural states converged to a limit-cycle attractor independent of the signal frequency, $\omega_{1}$.
[...]
The fixed-point analysis[14] showed that there were a few slow points acting as pseudo-saddles through which the neural activity passed after the first signal.
[...]
Then, the neural activities oscillated with slowly increasing amplitude towards the limit-cycle attractor. This increase, however, was so slow that the short-term memory was maintained for a sufficient amount of time.
```

## Method

The source trains a 256-unit firing-rate recurrent network by backpropagation through time with Adam and L2 regularization on the frequency comparison task, where the first and second signals are noisy sine waves separated by a delay with no input ([[ichikawa2021short]], Sections II.1-II.3). It examines trajectories in principal-component space with the second signal removed, identifies slow points from fixed-point analysis, and measures convergence to the limit cycle and dependence of oscillation amplitude on the first frequency.

## Remarks

- The source reports the same transient oscillatory mechanism with a longer delay, with velocity and noise-variance comparison tasks, and in excitatory-inhibitory and sparse networks.
- The source reports that line attractors were not shaped by learning in this task and discusses transient oscillation as an alternative to storing continuous information in multiple fixed-point attractors.
