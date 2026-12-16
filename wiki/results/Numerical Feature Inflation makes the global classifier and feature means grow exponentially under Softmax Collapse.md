---
type: result
summary: In an approximate neural collapse state under Softmax Collapse, a ReLU network's global classifier mean and feature mean grow exponentially and align anti-parallel.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2026glitching]]"
locator: "Theorem 3.7, Section 3.2; proof in Appendix C"
assumes: ["[[Cross-entropy loss]]", "[[The training loss is the mean over the batch examples]]", "[[Approximate neural collapse state]]", "[[Centred classifier rows form a self-dual frame with the centred class means]]", "[[The global weight mean is orthogonal to the centred classifier subspace]]", "[[Softmax Collapse of the float32 cross-entropy computation]]", "[[Class-balanced batches]]", "[[Gradient descent (definition)]]", "[[ReLU]]"]
independent-of: [target, initialization, regime]
about: ["[[Slingshot mechanism]]", "[[Neural collapse]]"]
review: draft
---

Write $w_k$ for the rows of the last-layer classifier, $\bar w$ for their mean over the $C$ classes, and $\bar\mu$ for the mean of the last-layer features over a class-balanced batch. Consider a [[ReLU|ReLU network]] trained by [[Gradient descent (definition)|gradient descent]] with [[Cross-entropy loss|cross-entropy loss]] using [[The training loss is the mean over the batch examples|mean reduction over a batch]] on [[Class-balanced batches|class-balanced batches]], with [[Softmax Collapse of the float32 cross-entropy computation|Softmax Collapse]] in the loss computation. Suppose the model is in an approximate neural collapse state and satisfies the geometric conditions of Proposition 3.6: the centred classifier rows $w_k - \bar w$ align with the centred class means and form a self-dual simplex equiangular tight frame (NC3′), and $\bar w$ is orthogonal to the subspace spanned by those centred rows. Then the expected update of $\bar w$ has a component along $-\bar\mu$, and the pair $(\bar w,\bar\mu)$ obeys a coupled linear recursion: if the rate of change of the residual probability mass $\rho$ on incorrect classes is negligible compared with the rate of change of $\lVert\bar w\rVert$, then $\lVert\bar w\rVert$ and $\lVert\bar\mu\rVert$ grow like $(1+\eta\rho/\sqrt C)^t$ and their directions tend to become anti-parallel.

> [!notation]
> - $\bar w$ — the mean of the last-layer classifier rows over the $C$ classes.
> - $\bar\mu$ — the mean of the last-layer feature vectors over a class-balanced batch.
> - $\rho$ — the expected residual probability mass on the incorrect classes.

```quote
Consider a ReLU network with CE loss on class-balanced batches as in Theorem 3.4.
Under the geometric assumptions of Proposition 3.6,
Softmax Collapse induces a positive feedback loop.
If the change of $\epsilon$ is negligible compared to the parameter dynamics (i.e., $|\dot{\epsilon}|\ll\frac{d}{dt}\|\bm{W}_{G}\|$),
The norms of the global weight mean $\bm{W}_{G}$ and feature mean $\bm{\mu}_{G}$ exhibit exponential growth after long-term training:

$\displaystyle\lim_{t\to\infty}\|\bm{W}_{G}^{(t)}\|$
$\displaystyle\propto\left(1+\frac{\eta\epsilon}{\sqrt{K}}\right)^{t}$

$\displaystyle\lim_{t\to\infty}\|\bm{\mu}_{G}^{(t)}\|$
$\displaystyle\propto\left(1+\frac{\eta\epsilon}{\sqrt{K}}\right)^{t}$

where $\bm{W}_{G}$ progressively aligns anti-parallel to $\bm{\mu}_{G}$:

$$\lim_{t\to\infty}\cos(\bm{W}_{G}^{(t)},\bm{\mu}_{G}^{(t)})\to-1$$
```

## Proof

The source proves the theorem in Appendix C.3. From Theorem 3.4 and Proposition 3.6 it writes the updates of the weight mean and the feature mean as a two-block linear system in which the mean classifier weight moves along the negative mean feature vector with coefficient $\eta\rho/C$ and the mean feature vector moves along the negative mean classifier weight with coefficient $\eta\rho$. The two eigenvalues of the system are $1\pm\eta\rho/\sqrt C$; the eigenvalue above one gives the exponential growth factor $1+\eta\rho/\sqrt C$, and its eigenvector has the two mean vectors anti-parallel. The source first proves the one-step drift in Theorem 3.4, assuming mean reduction for the loss in Appendix C.1.5, and the feature-gradient component in Proposition 3.6.

## Remarks

- The theorem does not itself prove a loss spike. Section 3.3 argues that after this growth the sample-level margin can fall back below the absorption threshold, the correct-class gradient reappears, and Adam's moments produce a much larger update that raises the loss; that mechanism for the spike is argued rather than stated in the theorem.
- The proof assumes mean reduction for the loss (Appendix C.1.5) and the geometric conditions of Proposition 3.6: NC1, NC2 and NC3′ plus the orthogonality of the global weight mean to the subspace spanned by the centred classifier rows.
- The theorem is stated for a ReLU network and names no particular architecture; the paper's experiments use a multilayer perceptron, a transformer, convolutional networks and a vision transformer.
- The source writes `W_k`, `W_G`, `\mu_G`, `\epsilon` and `K` for the rows of the classifier, the global weight mean, the global feature mean, the residual probability mass and the number of classes; this note writes $w_k$, $\bar w$, $\bar\mu$, $\rho$ and $C$, because the wiki spells the source's epsilon with a different command and reserves the Adam denominator constant for another symbol.
- The theorem's exponential growth concerns the global means of the last-layer weights and features under finite-precision Softmax Collapse and an approximate neural collapse geometry. It does not assume or conclude anything about the curvature of the loss landscape.
