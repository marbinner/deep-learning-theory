---
type: result
summary: For a label-preserving shift that mixes a low-dimensional source subspace with an orthogonal one, a small target sample can make first-layer tuning reach zero target loss while full fine-tuning stays positive at all times.
rigor: proved
kind: theorem
provenance: published
source: "[[lee2022surgical]]"
locator: "Section 3.2, Theorem 1; Appendix A.2"
assumes: ["[[Two-layer linear network with an unnormalized readout (definition)]]", "[[Squared loss]]", "[[Same noiseless linear target for source and target]]", "[[Source inputs lie with a density on a low-dimensional subspace]]", "[[Linear target is nonzero on nonzero source inputs]]", "[[Target distribution mixes the source distribution with an orthogonal subspace]]", "[[Random Gaussian initialization before source pretraining]]", "[[Source pretraining by gradient descent reaches zero source loss]]", "[[Fewer target samples than the source subspace dimension]]", "[[Gradient flow (definition)]]"]
models: ["[[Two-layer network]]"]
about: ["[[Layerwise costs of adaptation]]"]
review: draft
---

Take a [[Two-layer linear network with an unnormalized readout (definition)|two-layer linear network with an unnormalized readout]] trained on the [[Squared loss|squared loss]], with the source and target distributions satisfying [[Same noiseless linear target for source and target|the same noiseless linear target]], [[Source inputs lie with a density on a low-dimensional subspace|source inputs on a low-dimensional subspace]], [[Linear target is nonzero on nonzero source inputs|a nondegenerate linear target on that subspace]], and [[Target distribution mixes the source distribution with an orthogonal subspace|a target distribution that is half source and half orthogonal distribution]]. The network is initialized as in [[Random Gaussian initialization before source pretraining]] and pretrained by gradient descent as in [[Source pretraining by gradient descent reaches zero source loss]]. The target sample has $n < d_{\mathrm{src}}$ examples, as in [[Fewer target samples than the source subspace dimension]].

For every $\delta > 0$, there are an input dimension $d$, a network width $m$, source and target distributions satisfying these conditions, and a target sample size $n$ such that with probability at least $1 - \delta$ over the initial parameters and the target sample, both fine-tuning methods run by [[Gradient flow (definition)|gradient flow]] on the empirical target loss from the pretrained parameters satisfy

$$L_{\mathrm{trg}}\bigl(v_{\mathrm{ft}}(t), W_{\mathrm{ft}}(t)\bigr) > L_{\mathrm{trg}}\bigl(v_{\mathrm{fl}}^\infty, W_{\mathrm{fl}}^\infty\bigr) = 0 \qquad \forall t \ge 0,$$

where $v_{\mathrm{fl}}(t)$ is held fixed at its pretrained value while only $W_{\mathrm{fl}}(t)$ moves, and both $v_{\mathrm{ft}}(t)$ and $W_{\mathrm{ft}}(t)$ move in full fine-tuning. That is, first-layer tuning reaches zero population target loss in the limit while full fine-tuning has positive population target loss at every time along its trajectory.

> [!notation]
> - $\delta$ — the allowed failure probability of the guarantee.
> - $L_{\mathrm{trg}}$ — the population squared loss on the target distribution.
> - $v_{\mathrm{ft}}(t)$, $W_{\mathrm{ft}}(t)$ — the readout and first-layer weight matrix of full fine-tuning under gradient flow at time $t$.
> - $v_{\mathrm{fl}}(t)$, $W_{\mathrm{fl}}(t)$ — the readout and first-layer weight matrix of first-layer tuning under gradient flow at time $t$.

```quote
For any $\delta>0$, there exists $d,k,P_{\mathrm{src}},P_{\mathrm{trg}},n$ such that with probability at least $1-\delta$, first-layer tuning gets $0$ loss at convergence, but full fine-tuning gets higher (non-zero) loss throughout the fine-tuning trajectory:

$$L_{\mathsf{trg}}(v_{\mathrm{ft}}(t),B_{\mathrm{ft}}(t))>L_{\mathsf{trg}}(v_{\mathrm{fl}}^{\infty},B_{\mathrm{fl}}^{\infty})=0\quad\forall t.$$
```

## Proof

The source proves this in Appendix A.2 through two lemmas and chooses a width of one hidden unit. With a target sample satisfying the condition of Lemma 1 and with $n < d_{\mathrm{src}}$ so that the training examples miss a nonzero source direction, first-layer tuning reaches zero training loss because its objective is convex in the first-layer matrix and the pretrained readout is nonzero (lines 1449-1477). The zero training loss gives correct labels on the span of the orthogonal examples, which span the orthogonal subspace, and on the span of the source training examples; on the source subspace orthogonal to all source training examples, the projection of the first-layer matrix stays at its pretrained value by Lemma A.3 of Kumar et al. (2022), so those source directions are also correct (lines 1500-1518). Since the target distribution is the equal mixture of the source and orthogonal distributions, this gives zero population target loss, while $n < d_{\mathrm{src}}$ says that the source training examples do not span the source subspace (line 1540). For full fine-tuning, if the readout differs from its pretrained value, the loss is positive on the unseen source direction (lines 1544-1546). If it stays at its pretrained value, the balancedness invariant of gradient flow on the empirical target loss (Eq. (16)) together with zero loss on the source subspace forces the squared norm of the source-orthogonal component of the first-layer row vector to equal the fixed value required to attain zero loss on the orthogonal subspace (Eqs. (17), (20), (21) and (23)). Pretraining preserves that projection from the random Gaussian initialization (line 1602), so the equality holds with probability zero. Hence full fine-tuning has positive population target loss for all $t$.

## Remarks

- The theorem is existential in $d$, $m$, the distributions and $n$: it exhibits one label-preserving input shift and one small target sample where first-layer tuning beats full fine-tuning. It does not claim that first-layer tuning is better for every shift or every sample size; the source says larger target samples benefit from tuning more layers.
- The comparison is between tuning only the first layer and tuning all layers of a two-layer linear network. The full fine-tuning model has only one additional scalar parameter compared with first-layer tuning, yet the change in the readout is what causes the positive target loss in the construction.
- The source writes the first-layer matrix as `B`, the width as `k` and the time-indexed iterates as `B_{\mathrm{fl}}(t)`, `B_{\mathrm{ft}}(t)`; this note writes them as $W$, $m$, $W_{\mathrm{fl}}(t)$, $W_{\mathrm{ft}}(t)$.
- The result does not cover nonlinear networks, deep networks, other distribution shifts or parameter budgets split across non-contiguous layers.
