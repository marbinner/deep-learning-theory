---
type: result
summary: "Early stopping acts as an effective ridge penalty for wide networks, so an early-stopped network that would interpolate if trained to convergence fits benignly: its noise profile tends to zero as the sample size grows."
rigor: empirical
provenance: published
source: "[[mallinar2022benign]]"
locator: "Section 3, after Theorem 3.1"
assumes: ["[[Early stopping of an iterative algorithm]]"]
unreported: [data, target, initialization, objective, regime]
shows: ["[[Benign overfitting]]"]
about: ["[[Tempered and catastrophic overfitting]]"]
uses: ["[[Noise profile]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Train a wide network on noisy labels and stop it before it reaches zero training error: the [[Early stopping of an iterative algorithm|early stopping]] keeps the iterate at a finite time, which for a wide network acts as an effective ridge penalty. The source states, from the result of Ali and colleagues that early stopping acts as an effective ridge parameter for wide networks, that an early-stopped wide network should therefore fit benignly: its [[Noise profile]] tends to zero as the sample size grows, even when the labels carry noise, because the effective penalty keeps the fit from spending its capacity on the noise. The source reports this as a consequence of Theorem 3.1 rather than as a theorem of its own, and its experiments on binary SVHN show the profile of an early-stopped ResNet approaching zero test error as the training set grows, while the same network trained to interpolation keeps a positive error.

```quote
Early stopping is known to act as an effective ridge parameter for wide networks (Ali et al., 2019), and thus we should expect that early-stopped wide networks will fit benignly.
```

## Remarks

- This is a reading of an earlier result, not a new theorem: the source says "we should expect", and its own Limitations section lists the results for deep neural networks as entirely empirical.
- The effective ridge of early stopping is a penalty that grows with the training time rather than with the sample size, so the statement is about wide networks trained long enough that the stopping time plays the role of a penalty; the source does not say how the two scales compare, and this note records no condition on the regime.
- The same effective-ridge picture appears in [[Kernel regression learning curves]], where the penalty is the explicit ridge parameter and the risk of the fit is computed mode by mode: a positive penalty is what [[A ridge penalty or a slowly decaying spectrum fits benignly]] says makes the fit benign.
- The counterpart at the other end of training is [[Interpolating networks on noisy SVHN overfit in a tempered way]]: the same network, trained past the point where its training error reaches zero, has a profile that stays positive.