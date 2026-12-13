---
type: result
summary: 'The iterates of spherical online SGD stay incoherent over any horizon of flow time $\eta T = O(1)$: every coordinate of the parameter stays bounded by the initialization, the coordinate of the target and a log-factor over $\sqrt d$.'
rigor: proved
kind: lemma
provenance: published
source: "[[young2026when]]"
locator: "Lemma 4 and Corollary 1"
assumes: ["[[Bounded independent input coordinates]]", "[[Smooth activation with bounded weighted derivatives]]", "[[Spherical online SGD]]", "[[Uniform initialization on the sphere]]", "[[Spread target direction]]", "[[Dimension tending to infinity]]"]
independent-of: [objective]
models: ["[[Single-index models]]"]
review: draft
---

Train a single neuron on a realizable single-index target by [[Spherical online SGD|spherical online SGD]]: the parameter $w_t$ is a unit vector, the labels are $y_t = \varphi(v_\star^\top x_t)$ with no noise, and each step draws a fresh input $x_t$ from a product law with independent, mean-zero, unit-variance, bounded coordinates ([[Bounded independent input coordinates]]) and moves the parameter by the per-step gradient, projected back on the sphere, with learning rate $\eta = c/d$ for a constant $c$ and $T = C_T\, d$ steps from a uniform start ([[Uniform initialization on the sphere]]). The horizon $T = C_T\, d$ with $\eta = c/d$ is the flow-time regime $\eta T = O(1)$ the bound covers, which is what information exponent one requires; over longer horizons the source's Grönwall bound degrades — for information exponent two it grows to $d^{O(c)}$, which still gives $\lVert w_t \rVert_4^2 = o(1)$ for small $c$ — and no longer gives the conjectured rate (the source's Remark C.1 and Section 9). Let the activation $\varphi$ be smooth with bounded weighted derivatives and strictly increasing (the source's Assumption 2, [[Smooth activation with bounded weighted derivatives]]). Then over the whole run, with probability at least $1 - \delta$, every coordinate $j$ of the parameter stays as large as the initialization, the target and a fluctuation term allow:

$$\lvert w_{t,j} \rvert \le C^\star \Bigl( \lvert w_{0,j} \rvert + \lvert v_{\star,j} \rvert + \sqrt{\tfrac{\log(dT/\delta)}{d}} \Bigr)$$

for all $j \in [d]$ and all $t \le T$, where $C^\star$ depends only on the bound on the coordinates, on the activation and on $c\,C_T$, and not on the dimension. In particular, the coordinate bound is the form for an arbitrary target: it holds whatever the target direction is, and for every $j$ outside the support of $v_\star$ the coordinates stay at the initialization scale, $\lvert w_{t,j} \rvert \le C\sqrt{\log(dT/\delta)/d}$ (part (ii) of Corollary 1). From a uniform start and a target whose direction is **spread** ([[Spread target direction]]), the parameter stays incoherent as a whole: $\lVert w_t \rVert_\infty \le \tilde O(\sqrt{\log d / d})$ over the run, which is the bound that requires the spread condition (part (i) of Corollary 1, via $\lVert w \rVert_4^2 \le \lVert w \rVert_\infty$ on the sphere).

```quote
Let Assumptions 1 and 2 hold, $\eta=c/d$, $T=C_{T}d$, and $\delta\in(0,\tfrac{1}{2})$. There is $C^{*}=C^{*}(K,L,cC_{T})$ such that for $d\geq\mathrm{polylog}(dT/\delta)$, with probability $\geq 1-\delta$, simultaneously for all $j\in[d]$ and $t\leq T$,

$|w_{t,j}|\;\leq\;C^{*}\Bigl(|w_{0,j}|+|w^{*}_{j}|+\sqrt{\tfrac{\log(dT/\delta)}{d}}\Bigr).$
```

> [!notation]
> - $v_\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on. The source writes it `w^*`.
> - $w_0$ — the initial parameter of the run, a unit vector.
> - $C^\star$ — the constant of the delocalization bound: it depends on the bound on the coordinates, on the activation and on $c\,C_T$, and not on the dimension.
> - $C$ — the constant of the incoherence bound of Corollary 1, which depends on the same quantities.
> - $c$ — the constant in the learning rate $\eta = c/d$.
> - $T$ — the number of steps of the run; $C_T$ the constant with which it grows with the dimension.
> - $\delta$ — the probability of the event the bound fails on.
> - $q$ — the predictable normalization weights of the conjugated iteration, $q_t = \prod_{s<t} \lVert w_s - \eta g_s \rVert$.
> - $g$ — the per-step gradient of the squared loss on the single example, $g_t = (\varphi(u_t)-\varphi(v_t))\,\varphi'(u_t)\, x_t$.
> - $u$ — the projection of the input on the parameter, $u_t = w_t^\top x_t$.
> - $v$ — the projection of the input on the target direction, $v = v_\star^\top x$.
> - $s$ — an index over the steps of the run, in products and sums over past steps.

## Proof

The source proves it in Appendix C, in four steps. The spherical projection couples all coordinates at every step, so the proof first linearizes the iteration: with the predictable weights $q_t = \prod_{s<t} \lVert w_s - \eta g_s \rVert$, the projected update becomes $q_t w_t = w_0 - \eta \sum_{s<t} q_s g_s$, which removes the coupling, one of the two obstructions named by Bruna et al. 2023. The weights $q_t$ stay within constant factors of one by Freedman's inequality, since $\sum_t \lvert \log \lVert w_t - \eta g_t \rVert \rvert$ has conditional mean $O(\eta T) = O(1)$. A Taylor expansion in the single coordinate $x_{t,j}$ shows that the drift of coordinate $j$ depends only on $\lvert w_{t,j} \rvert$ and $\lvert v_{\star,j} \rvert$, and the martingale part is $O(\sqrt{\log(dT/\delta)/d})$ by Freedman; a discrete Grönwall argument then completes the proof with an amplification factor $\exp(O(\eta T))$, a dimension-free constant.

## Remarks

- This is the incoherence bound that Bruna et al. 2023 conjectured for spherical SGD under product laws (their Conjecture 4.18); the source says that for flow time $\eta T = O(1)$, which is what information exponent one requires, the bound of Corollary 1 is exactly that conjectured bound ([[bruna2023single]]). The bound is over $T = C_T\, d$ steps with $\eta = c/d$ fixed, so its flow time is $O(1)$: that is the regime it covers, and the reason the exponent-one analyses run over it. Over longer horizons the Grönwall bound still gives delocalization, but degraded: for information exponent two the factor grows to $d^{O(c)}$, which still gives $\lVert w_t \rVert_4^2 = o(1)$ for small $c$, though not the conjectured rate (the source's Remark C.1).
- The source's Corollary 1 has two parts, and the note's coordinate bound is the one for an arbitrary target: part (ii) holds for every target direction and every $j$ off its support, while the full $\lVert w_t \rVert_\infty$ incoherence of part (i) needs the spread condition of [[Spread target direction]], which the note's `assumes` names; from a uniform start the parameter begins incoherent ([[Uniform initialization on the sphere]]). The bound holds over any horizon with $\eta T = O(1)$, not only over $O(d)$ steps; over longer horizons the Grönwall bound still gives delocalization, degraded (see the first Remark).
- The lemma applies verbatim to any projected iteration with a per-step update whose factor is bounded by a constant times $\lvert u - v \rvert$, such as Oja's rule for streaming PCA (the source's Corollary 1, last sentence).
- The source's symbol for the activation is `\sigma` and for the bound on the coordinates `K`; this note writes $\varphi$ and follows [[Bounded independent input coordinates]] for the bound.