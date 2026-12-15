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

The shape of the data manifold changes how easily a network learns the high frequencies of a signal defined on it. The paper trains a network on a signal defined on a flower-shaped curve in the plane, with the number of petals $L$ varied. The signal is a sum of sinusoids at frequencies 20, 40, ..., 200 along the curve. As the number of petals grows, the spectral bias is attenuated, and the mean squared error curves of Fig 8(e) suggest that the larger the $L$, the easier the learning task; for the binary task, the classification accuracy of a single-frequency signal improves as $L$ grows along a column of Fig 9.

```quote
The set-up is similar to that of Experiment 1, and $\lambda$ is as defined in Eqn. 8 with frequencies $\kappa=(20,40,...,180,200)$, and amplitudes $A_{i}=1\,\forall\,i$. [...] The model $f$ is trained on the dataset $\{\gamma_{L}(z_{i}),\lambda(z_{i})\}_{i=1}^{N}$ with $N=1000$ uniformly spaced samples $z_{i}$ between $0$ and $1$. [...] The results demonstrate a clear attenuation of the spectral bias as $L$ grows. Moreover, Fig 8(e) suggests that the larger the $L$, the easier the learning task. [...] Observe that increasing $L$ (i.e. going up a column in Fig 9) results in better (classification) performance for the same target signal.
```

> [!notation]
> - $z_i$ — the parameter value of the $i$-th sample on the curve; the curve maps it to a point in the plane.

## Method

The data are 1,000 equally spaced points on the curve, mapped into the plane. The network is six layers deep and 256 units wide, trained with full-batch Adam for 50,000 steps on the mean squared error; the spectrum of the learned function composed with the curve is measured every 100 steps and averaged over ten runs, each with a different set of sampled $z_i$. The classification experiment thresholds the same signal and uses cross-entropy loss, for frequencies 50, 100, ..., 400 and numbers of petals 0, 2, ..., 20.

## Remarks

The paper explains the effect through the Fourier transform of the composition of the learned function with the curve. The coordinate functions of a curve with more petals carry higher frequencies, so a high frequency along the curve can be represented by a lower frequency in the plane. This is an argument from a stationary-phase approximation, not a theorem.