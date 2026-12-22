---
type: result
summary: "Two ReLU units pretrained on a one-direction task longer than a multiple of the log of the inverse learning rate do not learn a radial task by SGD for an exponentially long time; gradient flow learns it after a linear delay."
rigor: proved
kind: theorem
provenance: published
source: "[[zhao2026rare]]"
locator: "Theorem 1 with Corollaries 2 and 3"
assumes: ["[[Two trainable ReLU units on inputs in the plane]]", "[[Inputs uniform on a disk in the plane]]", "[[A one-direction source task followed by a radial target task]]", "[[Two ReLU units start with positive output weights on opposite sides of the source direction]]", "[[Squared loss]]", "[[L2 regularization (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Online batches from the data distribution]]", "[[Small constant learning rate]]", "[[Fixed finite width]]"]
shows: ["[[Loss of plasticity]]"]
uses: ["[[Gradient flow (definition)]]", "[[Population risk]]"]
about: ["[[Loss of plasticity]]", "[[Lifetime of a diffusion approximation to SGD]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Take [[Two trainable ReLU units on inputs in the plane|two ReLU units]] on [[Inputs uniform on a disk in the plane|inputs uniform on a disk]]. Train them [[A one-direction source task followed by a radial target task|first on the positive part of one coordinate and then on the norm of the input]], from [[Two ReLU units start with positive output weights on opposite sides of the source direction|a start in the set]] $\mathcal{K}$. Each phase minimizes $R(\theta) + \frac{\lambda}{2} \lVert \theta \rVert^2$, where $R$ is half the expected squared error on the label of the phase and $0 < \lambda \le 1/5$. Time is the number of steps times the learning rate $\eta$, and the source phase lasts for the time $T$. Say that the target is learned when its risk $R$ is at most $0.4$; the two units cannot reach this while they share one direction.

- **Gradient flow** in both phases learns the target after the time $\dfrac{\lambda}{2/\pi - \lambda} \, T + O(1)$, uniformly over the start in $\mathcal{K}$. Without pretraining it needs a bounded time.
- **SGD** in both phases, with a fresh batch of size $B$ at each step, behaves differently. For every $\delta \in (0,1)$ there are positive constants $C$, $c$, $\gamma$, $t_0$ and $T_0$ that do not depend on $B$, with $\gamma$ between $\lambda/2$ and $\lambda$, such that for small $\eta$, all $T \ge T_0$ and all horizons $T' \ge 0$, with probability at least
$$1 - \delta - \frac{C B}{\eta} \, \mathrm{e}^{-\gamma T} - C \Bigl( 1 + \frac{T + T'}{\eta} \Bigr) \mathrm{e}^{-c/\eta}$$
the pretrained network does not learn the target at any time up to $T'$, while SGD from the start in $\mathcal{K}$ without pretraining has learned it by the time $t_0$.

So for a fixed batch and small $\eta$, pretraining for a time between $C_0 \log(1/\eta)$ and $\mathrm{e}^{c/(2\eta)}$ makes SGD fail up to the time $\mathrm{e}^{c/(2\eta)}$ with probability at least $0.99$ (Corollary 2). For a fixed $T$ the prediction of gradient flow is right: SGD learns the target in a bounded time with a probability that tends to one as $\eta \to 0$ (Corollary 3). The failure appears only when $T$ grows as $\eta$ falls.

```quote
Uniformly over $\theta_{0}\in K$, fresh target GF reaches risk $0.4$ within a fixed time, and the warm GF hitting time satisfies [...] depending on the model, $\lambda$, $K$ and $\varepsilon$ but not on the batch size, such that for every [...] the fresh run succeeds, $\tau_{f}\leq t_{0}$, and the warm run fails throughout the horizon, $\tau_{w}(T)>H$. [...] cannot hold with a step-size threshold and constants uniform in $T$, since by Corollary 2 warm SGD fails once $T\geq C_{0}\log(1/\eta)$.
```

> [!notation]
> - $T$ — the duration of the source phase.
> - $\delta$ — a failure probability that can be chosen.
> - $C$, $C_0$, $c$, $\gamma$ — positive constants that depend on $\lambda$, $\mathcal{K}$ and $\delta$, and not on $\eta$, $B$ or $T$.

## Proof

In the source, Sections 6 and 7 and the appendices. Two units at a small angle differ in whether they are active only on a wedge of inputs, whose probability is proportional to the angle. On all other inputs one random linear map acts on both units, and weight decay makes them approach each other on average. The proof bounds the total probability that SGD ever draws an input in the wedge, along the exact recursion and without a diffusion approximation. The wedge shrinks at the rate of weight decay, so this sum does not grow with the number of steps. The last term of the bound is for the runs that leave the region in which this holds.

## Remarks

- It is a proved case of [[Loss of plasticity]] in the sense that a start from the initial weights succeeds and one from the pretrained weights does not. It covers two units, one pair of tasks and a set of starts of small probability.
- Weight decay causes the effect here. The source notes that it helps against the loss of plasticity in other experiments, and in its simulations noise that is added to each unit independently brings recovery back, while noise that both units share hardly does (Section 9 and Appendix 20).
- The comparison is between SGD and gradient flow. The source does not say what a diffusion approximation of SGD would do.
- The source writes the batch size as `b`, the horizon as `H` and the failure probability as `\varepsilon`.
