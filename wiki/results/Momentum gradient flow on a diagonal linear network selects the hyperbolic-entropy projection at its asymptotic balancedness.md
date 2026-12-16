---
type: result
summary: On a diagonal linear network, momentum gradient flow selects a Bregman projection under the hyperbolic entropy at a trajectory-dependent asymptotic balancedness.
rigor: proved
kind: theorem
provenance: published
source: "[[papazov2024leveraging]]"
locator: "Theorem 1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[More parameters than samples]]", "[[Momentum gradient flow]]", "[[Zero initial speed of momentum gradient flow]]", "[[Bounded trajectory of momentum gradient flow]]", "[[Nonzero asymptotic balancedness]]", "[[Infinite training time]]"]
independent-of: [data, target]
uses: ["[[Hyperbolic entropy]]", "[[Balancedness of a diagonal linear network]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of gradient descent]]", "[[Implicit bias of momentum]]"]
models: ["[[Diagonal linear network]]"]
architectures: []
review: draft
---

Consider the two-layer diagonal linear network in the factorization $c = a \odot q$ of [[papazov2024leveraging]], with predictor $\langle x, a \odot q \rangle$, trained on the [[Squared loss]] on $n < d$ samples. Run [[Momentum gradient flow|momentum gradient flow]] with parameter $\tau \ge 0$ from $(a_0, q_0)$ with zero initial speed, under the assumption that the trajectory is bounded and that the asymptotic balancedness $\Delta_\infty = \lim_{t \to \infty} |a_t^2 - q_t^2|$ has no zero coordinate. Then the recovered predictor coefficient vector $c^{\mathrm{MGF}} = a_\infty \odot q_\infty$ interpolates the data and satisfies

$$c^{\mathrm{MGF}} = \arg\min_{c^\star \in \mathcal{S}} D_{\psi_{\Delta_\infty}}(c^\star, \tilde{c}_0),$$

where $D_{\psi_{\Delta_\infty}}$ is the Bregman divergence of the [[Hyperbolic entropy|hyperbolic entropy]] at scale $\Delta_\infty$. The asymptotic balancedness and the perturbed initialization are

$$\Delta_\infty = \Delta_0 \odot \exp\!\bigl(-(I_+ + I_-)\bigr), \qquad \tilde{c}_0 = \frac{1}{4}\left(w_{+,0}^2 \odot \mathrm{e}^{-2I_+} - w_{-,0}^2 \odot \mathrm{e}^{-2I_-}\right),$$

with $w_{\pm} = a \pm q$ and $I_\pm$ the trajectory integrals of Lemma 1 of [[papazov2024leveraging]].

```quote
#### Theorem 1 .

The solution ${\theta}^{\texttt{MGF}}$ of MGF (4) interpolates the dataset and satisfies the following implicit regularisation:

$\displaystyle{\theta}^{\texttt{MGF}}=\argmin_{{\theta}^{\star}\in\mathcal{S}}\ D_{\psi_{{\Delta}_{\infty}}}({\theta}^{\star},\tilde{{\theta}}_{0}).$

In the above expression, $D_{\psi_{{\Delta}_{\infty}}}$ denotes the Bregman divergence with potential $\psi_{{\Delta}_{\infty}}$, where the asymptotic balancedness equals

$\displaystyle{\Delta}_{\infty}={\Delta}_{0}\odot\exp\big(-(I_{+}+I_{-})\big)$

and
$\tilde{{\theta}}_{0}=\frac{1}{4}(w_{+,0}^{2}\odot\exp\left(-2I_{+}\right)-w_{-,0}^{2}\odot\exp\left(-2I_{-}\right))$
denotes a perturbed initialisation term.
```

> [!notation]
> - $\mathcal{S}$ — the set of coefficient vectors $c^\star$ with $x_i^\top c^\star = y_i$ for all training examples.
> - $\psi_{\Delta_\infty}$ — the hyperbolic entropy at scale $\Delta_\infty$.
> - $D_{\psi_{\Delta_\infty}}$ — its Bregman divergence.
> - $I_+$, $I_-$ — the finite integral quantities of Lemma 1 of [[papazov2024leveraging]]; they depend on the whole trajectory and on $\tau$.
> - $\tilde{c}_0$ — the perturbed initialization entering the Bregman projection.

## Proof

The source proves the result in Appendix C.3. It shows that the predictor follows a momentum mirror flow with time-varying potentials (Proposition 4), integrates the equation to obtain the KKT conditions of the constrained minimization, and evaluates the asymptotic balancedness from the trajectory.

## Remarks

- The source stresses that $\Delta_\infty$ depends on the whole optimization trajectory in an intricate way, so it cannot in general compare the recovered interpolator with the gradient flow interpolator ([[papazov2024leveraging]], Section 3.2). The perturbed initialization is negligible in the source's experiments and is smaller than the square of the initial scale when the balancedness stays positive (Corollary 2).
- The theorem proves an implicit regularization at the *asymptotic* balancedness, not at the initial one; this is why momentum can change the selected interpolant although gradient flow's bias is set by $\Delta_0$ alone.
