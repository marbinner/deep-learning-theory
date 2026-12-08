---
type: result
summary: On a flower-shaped data manifold, more petals make a high-frequency signal defined on the manifold easier for a ReLU network to learn.
rigor: empirical
provenance: published
source: "[[rahaman2019spectral]]"
locator: "Section 4, Experiments 5 and 6"
uses: ["[[Frequency of a function]]"]
review: draft
---

The shape of the data manifold changes how easily a network learns high frequencies. The paper trains a network on a signal defined on a flower-shaped curve in the plane, with the number of petals varied. The signal is a sum of sinusoids at frequencies 20, 40, ..., 200 along the curve. As the number of petals grows, the network fits the higher frequencies earlier and more accurately, and the classification accuracy for a single high-frequency signal rises.

## Method

The data are 1,000 equally spaced points on the curve, mapped into the plane. The network is six layers deep and 256 units wide, trained with full-batch Adam for 50,000 steps on the mean squared error; the spectrum of the learned function composed with the curve is measured every 100 steps and averaged over ten runs, each with a different set of sampled $z_i$. The classification experiment thresholds the same signal and uses cross-entropy loss, for frequencies 50, 100, ..., 400 and numbers of petals 0, 2, ..., 20.

> [!notation]
> - $z_i$ — the parameter value of the $i$-th sample on the curve; the curve maps it to a point in the plane.

## Remarks

The paper explains the effect through the Fourier transform of the composition of the learned function with the curve. The coordinate functions of a curve with more petals carry higher frequencies, so a high frequency along the curve can be represented by a lower frequency in the plane. This is an argument from a stationary-phase approximation, not a theorem.