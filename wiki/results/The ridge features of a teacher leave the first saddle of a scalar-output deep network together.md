---
type: result
summary: "When a deep smooth network with one output first leaves the origin, its overlaps with all ridge functions of the teacher grow in fixed proportions, so there is one escape and not one for each feature."
rigor: proved
kind: corollary
provenance: published
source: "[[rawal2026theory]]"
locator: "Corollary 5.3 with Proposition 5.2"
assumes: ["[[Deep scalar network whose activation is linear plus a higher power near zero]]", "[[Centred inputs whose linear images have comparable moments]]", "[[Teacher of ridge functions along directions with a linear conditional mean]]", "[[The first layers start small and pass on the signal, and the other layers start at order one]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Fixed finite width]]"]
uses: ["[[The time of the first escape of a deep smooth network is set by the number of layers that start small]]", "[[Population risk]]"]
about: ["[[Saddle-to-saddle dynamics]]", "[[Escape from successive saddles]]"]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

In the setting of [[The time of the first escape of a deep smooth network is set by the number of layers that start small]], let the label come from a [[Teacher of ridge functions along directions with a linear conditional mean|teacher that is a sum of ridge functions]] with directions $v_k$, amplitudes $\beta_k$ and scaled projections $g_k$. Write $c_k = \Sigma v_k / s_k$ and $q = \sum_k \beta_k c_k$, suppose $q \ne 0$, and let $\omega$ be the smallest absolute cosine of the angle between $q$ and one of the $c_k$. Suppose $\omega > 0$.

Then at the time of the first escape the overlaps $\gamma_k = \mathbb{E}[f(x;\theta)\, g_k]$ of the network with the features of the teacher satisfy

$$\frac{\gamma_k}{\gamma_j} = \frac{c_k^\top q}{c_j^\top q} \Bigl( 1 + O(\zeta / \omega) \Bigr) , \qquad \zeta = \frac{\alpha}{\delta} + \zeta_0 ,$$

where the error $\zeta_0$ does not depend on $\alpha$ and vanishes as the neighbourhood of the origin in which the threshold $\delta$ is placed shrinks.

The ratios depend on the covariance and on the teacher, and not on the initialization. For orthonormal directions and isotropic inputs they are the ratios of the amplitudes, $\beta_k / \beta_j$. The features leave the saddle in one joint movement along $q$. The statement covers the overlaps up to the first escape only.

```quote
so that the ratios are determined only by $\Sigma$ and the teacher, and are independent of the initialization. [...] so the teacher modes drive one joint departure from the saddle rather than separate leading-order departures.
```

> [!notation]
> - $c_k$ — the correlation of the input with the projection $g_k$, a vector.
> - $q$ — the sum of the $c_k$ weighted by the amplitudes, a vector along $\mathbb{E}[yx]$.
> - $\omega$ — the smallest absolute cosine of the angle between $q$ and a $c_k$.
> - $\gamma_k$ — the overlap of the network with feature $k$ of the teacher.
> - $\zeta$ — the relative error of the direction in which the network has grown.
> - $\zeta_0$ — the part of this error that comes from the terms beyond the linear one.

## Proof

In the source, Section 5. To leading order the gradient of the first layer has one fixed row direction, that of $q$. So the product of the weight matrices turns to $q$ as it grows beyond its initial size, and each overlap is its projection on one $c_k$.

## Remarks

- The reason is the single output. With several outputs the correlation between label and input is a matrix, and its singular directions can grow at different times, as in [[Singular modes of a deep linear network are learned in order of decreasing singular value]]. The source makes this comparison (Section 6.2).
- It does not say that the features are learned together to the end. At the escape the network is still small and close to linear. The source leaves open whether the nonlinear parts of the features are then learned in stages.
