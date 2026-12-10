---
type: result
summary: In a wide random network the correlation of two inputs is stable at one exactly when the stretch factor is below one, so the plane of weight and bias variances splits into an ordered and a chaotic phase.
rigor: heuristic
provenance: published
source: "[[poole2016exponential]]"
locator: "Section 3, Eqs. (6) and (7) and the paragraph after Eq. (7)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]", "[[Asymptotic depth]]"]
independent-of: [data, target, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Order-to-chaos transition]]"]
about: ["[[Edge of chaos]]"]
review: draft
---

Consider a network with [[Gaussian initialization of a fully connected network|Gaussian weights and biases]] in the [[wide hidden layers|limit of large width]], with a nonlinearity $\varphi$ for which the variance recursion has a fixed point $q^\star$, and two inputs passed through it. Let $c_l$ be the correlation between their pre-activations in layer $l$, and let $\chi_1$ be the [[stretch factor]]. Once the variance of each input has reached $q^\star$, the map that takes $c_l$ to $c_{l+1}$ has a fixed point at complete correlation, $c_l = 1$, for every choice of the weight and bias variances.

If $\chi_1 < 1$ the fixed point at complete correlation is stable, so $c_l \to 1$ with depth and the two inputs become asymptotically correlated. If $\chi_1 > 1$ it is unstable, and $c_l$ converges to a second fixed point $c^\star < 1$, so the two inputs become asymptotically decorrelated. The curve $\chi_1(\sigma_w^2, \sigma_b^2) = 1$ is therefore a phase boundary in the plane of weight and bias variances: on one side the network is in the ordered phase, on the other in the chaotic phase. For a hyperbolic tangent network with a fixed finite bias variance, the source describes three regions as the weight variance increases: complete correlation, then an intermediate fixed point with $0 < c^\star < 1$, then maximal decorrelation at $c^\star = 0$ (Section 3).

> [!notation]
> - $c_l$ — the correlation between the pre-activations of two inputs in layer $l$.
> - $c^\star$ — the correlation to which $c_l$ converges with depth.

```quote
However, the stability of this fixed point depends on the slope of the map at $1$, which is [...] If the slope $\chi_{1}$ is less than $1$, then the $\mathcal{C}$-map is above the unity line, the fixed point at $1$ under the $\mathcal{C}$-map in (6) is stable, and [...] nearby points become more similar over time. Conversely, if $\chi_{1}>1$ then this fixed point is unstable, and nearby points separate as they propagate through the layers. [...] Thus the equation $\chi_{1}(\sigma_{w},\sigma_{b})=1$ yields a phase transition boundary in the $(\sigma_{w},\sigma_{b})$ plane, separating it into a chaotic (or ordered) phase, in which nearby points separate (or converge).
```

## Derivation

The source derives the correlation map in Section 3, Eq. (5), and linearizes it about complete correlation. The slope at that point is the stretch factor of Eq. (7), and the rest follows from the stability of a one-dimensional map: below one the distance to the fixed point shrinks, above one it grows. The source checks the map and its fixed points against simulations of a hyperbolic tangent network with 1000 hidden units (Figure 2).

## Remarks

- The source's symbol for the correlation is `c^l_{12}`; this note writes $c_l$.
- The statement is a mean-field statement: the pre-activations of the two inputs are replaced by Gaussians with the covariance that the previous layer fixes, which is exact in the limit of large width and an approximation at finite width.
- The transition is called transient chaos because a feed-forward network has finite depth: the divergence of nearby inputs is truncated at the output, and the source does not claim that the network is chaotic in the sense of a dynamical system evolving in time (Section 3).
- The statement says nothing about training. It is about the correlation of two inputs at initialization.
