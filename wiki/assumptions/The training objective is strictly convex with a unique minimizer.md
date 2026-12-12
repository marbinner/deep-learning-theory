---
type: assumption
summary: The training objective is a twice continuously differentiable strictly convex function of the parameters, so it has a unique minimizer and its Hessian there is positive definite.
axis: objective
source: "[[liu2024sophia]]"
locator: "Assumption 4.1"
review: draft
---

The training objective $\mathcal{L}$ is twice continuously differentiable and strictly convex, with $\theta^\star$ its unique minimizer; the source denotes the smallest eigenvalue of the Hessian at the minimizer, $\lambda_{\min}(\nabla^2 \mathcal{L}(\theta^\star))$, by $\mu$.

```quote
$L:\mathbb{R}^{d}\to\mathbb{R}$ is a twice continuously differentiable, strictly convex function with $\theta^{*}$ being its minimizer. For convenience, we denote $\lambda_{\min}(\nabla^{2}L(\theta^{*}))$ by $\mu$.
```

> [!notation]
> - $\mu$ — the smallest eigenvalue of the Hessian of the loss at its minimizer.

## Remarks

- The source writes the objective as `L` and its minimizer as `\theta^{*}`; the wiki writes $\mathcal{L}$ and $\theta^\star$, and keeps the source's $\mu$.
- The source does not state that $\mu$ is positive; the proof of its Lemma D.4 reads that "$\nabla^{2}L$ is continuous and positive definite by Assumption 4.1". Strict convexity gives a unique minimizer, and twice continuous differentiability lets the next condition speak of the Hessian; neither follows from convexity alone.
- Together with [[The Hessian changes by at most a factor of two within a ball]] it is the whole standing assumption of the condition-number-free runtime bound of [[liu2024sophia]], Theorem 4.3.
