---
type: result
summary: In a sequential neural-collapse model with task-balanced replay, the past-class feature signal-to-noise ratio is asymptotically proportional to r² = (omega/(1-omega))², so as t grows any non-empty buffer keeps it bounded away from zero.
rigor: proved
kind: corollary
provenance: published
source: "[[lanzillotta2026heads]]"
locator: "Theorem 3 and Corollary 2, Section 4.2.3; the proof in Appendix C.8 is that of Theorem 7 and Corollary 4"
assumes: ["[[Sequential neural collapse in the terminal phase of training]]", "[[Replay mixture model of past-class feature distributions]]", "[[Task-balanced replay]]"]
about: ["[[Memory needed for continual learning]]", "[[Feature erasure versus readout drift]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

In the terminal phase of sequential neural-collapse training with replay, let two past-task classes have mixing coefficient $\omega\in(0,1]$ in the [[Replay mixture model of past-class feature distributions|replay mixture]] and let $r=\omega/(1-\omega)$. Write $\beta_t$ for the squared norm of the centered class means, $\delta_t$ for the within-class feature variance, $\upsilon=1-\eta\lambda$, and $t_0$ for the start of the terminal phase. Under [[Sequential neural collapse in the terminal phase of training|sequential neural collapse]], the signal-to-noise ratio $\operatorname{SNR}$ between the two classes satisfies

$$\operatorname{SNR}\;\asymp\;\frac{r^2\beta_t+\upsilon^{2(t-t_0)}}{r^2\delta_t+\beta_t+\upsilon^{2(t-t_0)}}.$$

If $\omega>0$, with task-balanced replay (each task equally represented in each training batch), the two classes decoded by the same head, and class-mean norms following the same growth pattern across tasks, the buffer is non-empty and $\operatorname{SNR}\asymp r^2$ as $t\to\infty$: feature-space separability does not vanish asymptotically. The strength $r^2$ increases with $\omega$ and hence with buffer size.

```quote
#### Theorem 3 (Lower bound on separability with replay) .

Let $c,c^{\prime}$ be past-task classes and $\pi\in(0,1]$ the buffer mixing coefficient. In the TPT,

$$\operatorname{SNR}(c,c^{\prime})\in\Theta\!\left(\frac{r^{2}\,\beta_{t}+\upsilon^{2(t-t_{0})}}{r^{2}\,\delta_{t}+\beta_{t}+\upsilon^{2(t-t_{0})}}\right),\quad\text{where }r^{2}=\frac{\pi^{2}}{(1-\pi)^{2}}.$$

#### Corollary 2 .

If $\pi>0$ (non-empty buffer), the SNR does not vanish: $\operatorname{SNR}(c,c^{\prime})\in\Theta(r^{2})$ as $t\to\infty$.

The corollary formalizes the intuition that any non-empty buffer anchors features in $S$. The anchoring strength $r^{2}$ grows with buffer size.[...]
```

> [!notation]
> - $\omega$ — the buffer mixing coefficient: the fraction of the neural-collapse component in the replay mixture; the source writes `\pi`.
> - $r$ — the ratio $\omega/(1-\omega)$.
> - $c$ — a past-task class.
> - $\operatorname{SNR}(c,c')$ — the signal-to-noise ratio between past classes $c$ and $c'$, defined as $\lVert\mu_c-\mu_{c'}\rVert^2/\operatorname{tr}(\Sigma_c+\Sigma_{c'})$.
> - $\mu_c$ — the mean feature of class $c$.
> - $\beta_t$ — the squared norm of the centered class means at time $t$; $\beta_t^A$ is the same norm summed over the active heads, and equals $\beta_t$ in the single-head case.
> - $\delta_t$ — the within-class feature variance at time $t$.
> - $t_0$ — the time at which the terminal phase starts.
> - $\upsilon$ — the factor $1-\eta\lambda$ by which signal in the inactive subspace decays each step.

## Proof

The proof is given in Appendix C.8 of the source, as Theorem 7 and its proof and Corollary 4: Theorem 3 states the bound for two past-task classes under the replay mixture, and Appendix C.8 proves a generalization of the same bound, in the multi-head form with the head-averaged $\beta_t^A$ in place of $\beta_t$ and $r$ built from the two mixing proportions $\pi_1,\pi_2$, for two replay-buffer classes decoded by the same head, with the class-mean norms of each task following the same growth pattern, under balanced sampling where each task is equally represented in each training batch. It writes the mean and covariance of each past-class feature distribution as the mixture of the neural-collapse and out-of-distribution components, takes the ratio of the squared mean separation to the sum of the within-class variances, and reads the limit as $t\to\infty$ under the neural-collapse asymptotics.

## Remarks

- The statement is asymptotic and uses the mixture model of [[Replay mixture model of past-class feature distributions]]; the mixing coefficient $\omega$ is not derived from the buffer size, and the source calls its concentration scaling for buffer estimates heuristic (Appendix C.8).
- Preserving asymptotic feature separability is not the same as keeping classification error bounded: the source reports that the buffer's empirical covariance is rank-deficient, blind to the variance in the directions the neural-collapse subspace does not span, and that this gap from the population covariance persists until the buffer approaches full size (Section 4.3).
- The result concerns sequential image classification with old and new classes or domains, not tasks generated by a rotating latent subspace, and it gives no number of examples needed for a target error.
- On [[Feature erasure versus readout drift]]: the problem asks when the information of a first task survives a second one in the representation, even though a retrained readout can no longer find it. In this note's setting — the terminal phase of sequential neural-collapse training with task-balanced replay, under the postulated [[Replay mixture model of past-class feature distributions|replay mixture model]] — Theorem 3 and Corollary 2 state the bound, and Theorem 7 and Corollary 4 of Appendix C.8 prove it under the same-head, same-growth-pattern and task-balanced conditions: for $\omega>0$ the signal-to-noise ratio $\operatorname{SNR}\asymp r^{2}$ does not vanish as $t\to\infty$, so in this asymptotic setting the feature-space separability of the past classes is preserved, not erased. The source separately accounts for the residual gap on the readout side — a finite buffer's covariance is rank-deficient and its means inflated, so the classifier fitted to the buffer is under-determined and can be statistically blinded to the separability the features retain (Section 4.3) — while its Limitations leave the transient onset of forgetting unmodelled. The result is asymptotic and gives no few-example recovery condition, and $\omega$ is not derived from the buffer size.
