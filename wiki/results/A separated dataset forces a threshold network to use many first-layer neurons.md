---
type: result
summary: For every minimum distance delta there is a delta-separated dataset that any threshold network memorizing it needs at least Omega(1/(sqrt(delta) log(1/delta))) first-layer neurons for.
rigor: proved
kind: theorem
provenance: published
source: "[[rajput2021]]"
locator: "Theorem 2"
about: ["[[Memorization capacity]]"]
assumes: ["[[Inputs separated by a minimum distance]]", "[[Threshold network (definition)]]"]
independent-of: [target, initialization, objective, algorithm, regime]
review: draft
---

For every $0 < \delta \le 1/2$ there is a dataset of $n$ points in $\mathbb{R}^d$, with

$$n \in \left[\frac{C_1 d^2 \log^2(d/\delta)}{\delta}, \left(\frac{C_2}{\delta}\right)^{d/2}\right],$$

that is [[Inputs separated by a minimum distance|$\delta$-separated]] and that every [[Threshold network (definition)|threshold network]] which [[Memorization of a dataset (definition)|memorizes]] needs at least

$$\Omega\left(\frac{1}{\sqrt{\delta}\,\log(1/\delta)}\right)$$

neurons in its first layer to fit. The constants $C_1, C_2$ do not depend on $n$, $d$ or $\delta$.

> [!notation]
> - $C_1$ — a universal constant that does not depend on the sample size, the dimension or the separation.
> - $C_2$ — a universal constant that does not depend on the sample size, the dimension or the separation.

```quote
For every $0<\delta\leq\frac{1}{2}$ and some universal constants $C_{1}$ and $C_{2}$, there exists a dataset of size $n\in\left[\frac{C_{1}d^{2}\log^{2}(d/\delta)}{\delta},\left(\frac{C_{2}}{\delta}\right)^{\frac{d}{2}}\right]$ satisfying the $\delta$-separation condition such that any threshold network that can memorize it needs $\varOmega\left(\frac{1}{\sqrt{\delta}\log(1/\delta)}\right)$ neurons in the first layer.
```

## Proof

The source proves the result in its appendix (Section 7 sketches the construction). The dataset is a union of clusters on the unit sphere: $\sqrt{n}$ cluster centers are drawn uniformly, and around each center $\sqrt{n}$ points are drawn from a cap of radius $\sqrt{\delta}$, so that every pair of points is at least $\delta$ apart. A first-layer neuron is a hyperplane, and for every pair of points with different labels some hyperplane must pass between them. In high dimension the points of a cluster concentrate within distance $\sqrt{\delta/d}$ of its center, so a hyperplane that separates a constant fraction of a cluster must pass close to its center, and any hyperplane can do this for only a $\sqrt{\delta}$ fraction of the clusters. Counting the clusters that a hyperplane can separate gives the lower bound on the number of first-layer neurons.

## Remarks

- The bound is on the number of neurons in the first layer, not on the total number of weights, and it is a lower bound for threshold networks; the same paper shows that any learning algorithm that memorizes separated datasets needs $\Omega(n)$ bits, which is a different measure.
- Together with the upper bound of [[A threshold network memorizes any separated dataset with almost linearly many neurons]], it shows that the minimum distance $\delta$ changes the architecture a threshold network needs: as $\delta$ shrinks the first layer must grow.
- The dataset satisfies both forms of separation that the source defines, angular separation and normalized minimum distance, up to a constant factor.
