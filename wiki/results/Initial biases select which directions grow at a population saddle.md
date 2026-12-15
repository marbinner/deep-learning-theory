---
type: result
summary: "Equal and opposite hidden biases keep the initial function zero and select different leading times to the same first gain."
kind: theorem
rigor: proved
assumes: ["[[Bias interventions on the four parity rectifiers]]"]
quantity: ["[[Time to a specified drop in population risk]]", "[[Fraction of predictable squared loss recovered]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Sparse parity]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Use the [[Bias interventions on the four parity rectifiers|zero, suppression and reinforcement starts]]. Let the required [[Fraction of predictable squared loss recovered|fraction of available gain]] be $s_n\to0$ with $n s_n\to\infty$. Define

$$\kappa=\frac{\sqrt{61}-5}{96},\qquad
\kappa_0=\frac{\sqrt{13}-3}{32},\qquad
q(\mu)=\frac{1}{1+(16\mu)^{-2}}.$$

Choose the magnitude $\mu$ of the relevant negative eigenvalue and effective readout force $v$ from the table. All its gradients refer to the same zero-bias reference point.

| Initial biases | $\mu$ | $v$ |
| --- | --- | --- |
| Zero | $\kappa$ | $\hat u_\perp$ |
| Reinforce the contrasts | $\kappa$ | $2\hat u_\perp$ |
| Suppress the contrasts | $\kappa_0$ | $\hat u_\parallel$ |

For each row, with probability tending to one the actual [[Time to a specified drop in population risk|first passage time]] $\tau(\beta^2 s_n/2)$ equals the first positive integer $t$ for which

$$\frac{(1+4\mu)^{2t} q(\mu)\lVert v\rVert^2}{\mu\beta^2}\ge s_n.$$

In particular, at $s_n=1/\sqrt n$ the leading time is $\log n/(4\log(1+4\mu))$ up to a term bounded in probability. The delay of suppression relative to reinforcement therefore tends to infinity in probability. The two bias changes have equal norm, tending to zero in probability, and give identical initial predictions on every input.

> [!notation]
> - $s_n$, $\mu$, $v$, $q$ — gain level, selected curvature magnitude, effective readout force and fraction of a growing eigenvector's squared norm in the readout.
> - $\kappa$, $\kappa_0$ — curvature magnitudes for the contrast and constant directions.

## Proof

By the [[Finite samples start feature learning at a population saddle|spectrum at zero bias]], the negative eigenvalues are $-\kappa$ in the three contrast directions and $-\kappa_0$ in the constant direction. Projecting a readout-only force supported on one of these spaces onto the corresponding growing eigenspace multiplies its squared norm by $q(\mu)$. Its signed bias-to-readout ratio there is $-1/(16\mu)$.

At zero biases the empirical readout force $\hat u$ is a mean of centered bounded vectors with covariance of the individual vector equal to $F$, positive definite with eigenvalues $5/48$ and $3/16$. Hence $\sqrt n\hat u$ converges to a nondegenerate centered Gaussian. Both bias changes are $O_{\mathbb P}(1/\sqrt n)$, so with probability tending to one no sign of an initial preactivation changes. The smallest absolute preactivation before the change is $1/\sqrt3$.

By the [[Biases can make the empirical gradient exactly zero without changing the initial predictions|affine dependence on the biases]] the new force is confined to the readout and equals

$$\hat u+\hat D b=\hat u-b/16+(\hat D+I/16)b.$$

The last term is $O_{\mathbb P}(1/n)$, since $\hat D$ is an average of bounded diagonal matrices with mean $-I/16$. Suppression leaves $\hat u_\parallel$ to leading order, with only an $O_{\mathbb P}(1/n)$ force in the faster contrast directions. Reinforcement leaves $\hat u_\parallel+2\hat u_\perp$ to leading order. After scaling by $\sqrt n$ each selected projection has a limiting norm with no atoms, positive almost surely, by the Gaussian limit and positive readout shares.

For suppression the two growth factors satisfy

$$1+4\kappa < (1+4\kappa_0)^2,$$

by substitution. Thus the [[Time to a risk drop from a perturbed saddle with a weaker growing direction|perturbed saddle result]] applies with force scale $1/\sqrt n$ in all three cases. Since the initial predictor is zero, recovering $s_n$ means dropping the population risk by $\beta^2 s_n/2$. This gives the forecast. The timing difference follows since $\kappa_0<\kappa$. ∎

## Remarks

This intervention uses labeled data before the first update. It is a controlled way to separate two growth rates, with no claim that suppressing a direction improves the final predictor.
