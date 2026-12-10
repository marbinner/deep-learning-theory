---
type: result
summary: For the square loss, the relative gap between the trained model and its linearization grows only as the square of the number of steps divided by the output scale.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2019lazy]]"
locator: "Theorem 2.3"
assumes: ["[[Large output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[Squared loss]]"]
review: draft
---

Consider the [[Squared loss|square loss]] $\Phi(y) = \frac{1}{2} \lVert y - y^\star \rVert^2$ for some target $y^\star$, and suppose that on a ball of radius $C_{\mathrm{ball}}$ around the initialization $\theta_0$ the model $h$ is $\mathrm{Lip}(h)$-Lipschitz and its differential $\mathrm{J}h$ is $\mathrm{Lip}(\mathrm{J}h)$-Lipschitz. Train the scaled objective

$$G_\alpha(\theta) = \frac{1}{\alpha^2} \Phi(\alpha h(\theta))$$

by [[Gradient flow (definition)|gradient flow]]. Then for any number of steps $N > 0$ and the corresponding time $T = N / \mathrm{Lip}(h)^2$, as long as

$$\alpha \ge N \lVert \alpha h(\theta_0) - y^\star \rVert / (C_{\mathrm{ball}}\, \mathrm{Lip}(h)),$$

it holds

$$\frac{\lVert \alpha h(\theta_\alpha(T)) - \alpha \bar h(\bar\theta_\alpha(T)) \rVert}{\lVert \alpha h(\theta_0) - y^\star \rVert} \le \frac{N^2}{\alpha} \frac{\mathrm{Lip}(\mathrm{J}h)}{\mathrm{Lip}(h)^2} \lVert \alpha h(\theta_0) - y^\star \rVert .$$

The exponential dependence on the horizon of the previous theorem is removed: the gap grows only as $N^2/\alpha$, so for a fixed accuracy the scale $\alpha$ needs to grow only linearly in the number of steps and in the distance to the target.

```quote
Theorem 2.3 (Square loss, quantitative). Consider the square loss $R(y)=\frac{1}{2}\|y-y^{\star}\|^{2}$ for some $y^{\star}\in\mathcal{F}$ and assume that for some (potentially small) $r>0$, $h$ is $\mathrm{Lip}(h)$-Lipschitz and $Dh$ is $\mathrm{Lip}(Dh)$-Lipschitz on the ball of radius $r$ around $w_{0}$. [...] Then for an iteration number $K>0$ and corresponding time $T\coloneqq K/\mathrm{Lip}(h)^{2}$, it holds [...] Laziness only depends on the local properties of $h$ around $w_{0}$.
```

> [!notation]
> - $\mathrm{J}$ — the differential of the model with respect to its parameters, written $\mathrm{J}h$; the source writes `Dh` for it.
> - $\mathrm{Lip}$ — the Lipschitz constant of the function in brackets.
> - $h$ — the model: a map from the parameters to the output that the loss is applied to.
> - $\Phi$ — the loss, a function of the output of the model; the source writes `R` for it.
> - $G_\alpha$ — the training objective of the scaled model; the source writes `F_\alpha` for it.
> - $\bar h$ — the linearization of the model at the initialization.
> - $y^\star$ — the target that the square loss compares the output with.
> - $N$ — a number of steps.
> - $T$ — the time horizon on which the bounds hold: the time that the gradient flow reaches in $N$ steps of size $1/\mathrm{Lip}(\nabla G_\alpha)$; the source writes `K` for $N$, which in this wiki is a kernel.
> - $C_{\mathrm{ball}}$ — the radius of the ball around $\theta_0$ on which the Lipschitz conditions hold.

## Proof

In the source, Section 2.2 and Appendix B.2: integrate the difference of the two gradient flows in the metric induced by $h$, tracking the constants in the Lipschitz quantities.

## Remarks

- The source writes `K` for the number of steps; this wiki reserves $K$ for a kernel, so the statement writes $N$.
- Laziness under this bound depends only on the local properties of $h$ around $\theta_0$, which for a homogeneous model vary strongly over the parameter space (Section 2.2).
- The theorem bounds one time $T$; as in the previous result the constants are those of the square loss and the bound is polynomial in $N$.
