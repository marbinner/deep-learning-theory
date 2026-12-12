---
type: result
summary: "To leading order in the inner step size, the meta-gradient of MAML, of first-order MAML and of Reptile are the gradient of the expected loss minus a term that maximizes within-task gradient alignment."
rigor: heuristic
provenance: published
source: "[[nichol2018first]]"
locator: "Section 5.1, Equations (37), (39) and (41)"
assumes: ["[[A task gives a sequence of minibatch losses]]", "[[The inner loop is k steps of plain SGD]]"]
independent-of: [target, architecture, initialization, objective, regime]
about: ["[[Meta-learning theory]]"]
shows: []
quantity: []
uses: ["[[Model-agnostic meta-learning (definition)]]", "[[Task]]"]
models: []
review: draft
---

Let a task present $k$ minibatches in a row, with losses $\ell_{\mathrm{b},1}, \dots, \ell_{\mathrm{b},k}$, and let the inner loop be $k$ steps of gradient descent of step size $\alpha$ from the initialization $\varphi_1$, with $g_i$ the gradient at the $i$-th step, $\bar g_i$ the gradient at $\varphi_1$ and $\bar H_i$ the Hessian at $\varphi_1$. Writing $\mathrm{AvgGrad} = \mathbb{E}_{\tau_{\mathrm{task}},\mathrm{b},1}[\bar g_1]$ for the gradient of the expected loss over tasks and minibatches and $\mathrm{AvgGradInner} = \mathbb{E}_{\tau_{\mathrm{task}},\mathrm{b},1,2}[\bar H_2 \bar g_1]$ for the expected Hessian–gradient inner product, the meta-gradients to leading order in $\alpha$, for SGD with $k \ge 2$, are

$$\mathbb{E}\left[g_{\mathrm{MAML}}\right] = (1)\,\mathrm{AvgGrad} - (2(k-1)\alpha)\,\mathrm{AvgGradInner} + O(\alpha^2),$$

$$\mathbb{E}\left[g_{\mathrm{FOMAML}}\right] = (1)\,\mathrm{AvgGrad} - ((k-1)\alpha)\,\mathrm{AvgGradInner} + O(\alpha^2),$$

$$\mathbb{E}\left[g_{\mathrm{Reptile}}\right] = (k)\,\mathrm{AvgGrad} - \left(\tfrac{1}{2}k(k-1)\alpha\right)\,\mathrm{AvgGradInner} + O(\alpha^2).$$

The first term of each brings the parameters towards the minimum of the expected loss over tasks; the second, whose ratio to the first increases linearly with the step size $\alpha$ and with the number of inner steps $k$ (and goes MAML > FOMAML > Reptile), maximizes the inner product between the gradients on different minibatches of one task, which is what makes one gradient step improve the loss on the other minibatch. The approximation is a Taylor expansion and holds only for small $\alpha k$. The source writes the coefficients for $k = 2$ first, in its Equations (33) to (35), each with the remainder $O(\alpha^2)$, and then extends the calculations to the general case $k \ge 2$, its Equations (37), (39) and (41); the source prints those three expected meta-gradients without the remainder — only its un-expected Equations (36), (38) and (40) carry it — and the statement above writes the three expansions with the remainder for $k \ge 2$, the remainder being the one the source states for $k = 2$.

```quote
Thus, $(-\mathrm{AvgGradInner})$ is the direction that increases the inner product between gradients of different minibatches for a given task, improving generalization. [...] Finally, we can extend these calculations to the general $k\geq 2$ case: [...] As in the $k=2$, the ratio of coefficients of the $\mathrm{AvgGradInner}$ term and the $\mathrm{AvgGrad}$ term goes $\text{MAML}>\text{FOMAML}>\text{Reptile}$. However, in all cases, this ratio increases linearly with both the stepsize $\alpha$ and the number of iterations $k$. Note that the Taylor series approximation only holds for small $\alpha k$.
```

> [!notation]
> - $\mathrm{AvgGrad}$ — the gradient of the expected loss: the average over tasks and minibatches of the gradient at the initialization.
> - $\mathrm{AvgGradInner}$ — the expected Hessian–gradient inner product: the average over tasks and pairs of minibatches of the Hessian of one minibatch times the gradient of the other, at the initialization.
> - $g_i$ — the gradient of the $i$-th minibatch loss at the $i$-th step of the inner loop.
> - $\ell_{\mathrm{b}}$ — the loss of a minibatch of a task, the wiki's loss symbol with an upright `b` for batch; its subscript $i$ names the minibatch.
> - $\tau_{\mathrm{task}}$ — a task drawn from a distribution over tasks.
> - $\bar g_i$ — the gradient of the $i$-th minibatch loss at the initialization $\varphi_1$.
> - $\bar H_i$ — the Hessian of the $i$-th minibatch loss at the initialization $\varphi_1$.
> - $g_{\mathrm{MAML}}$, $g_{\mathrm{FOMAML}}$, $g_{\mathrm{Reptile}}$ — the meta-gradient of the algorithm with that name, at $\varphi_1$.
> - $\varphi_1$ — the initialization the inner loop starts from.

## Derivation

The source derives it in Section 5.1: it expands each inner-loop gradient to first order in $\alpha$ by Taylor's theorem (its Equations 13 to 16), writes the MAML meta-gradient as a product of inner-loop Jacobians (its Equation 21), expands that product to leading order (its Equations 22 to 24), and takes the expectation over the task and the minibatches, which leaves only the two terms above.

## Remarks

- The result is an expansion, not a theorem: it is exact only to leading order, and the source states that the Taylor approximation holds only for small $\alpha k$ (its line 415).
- The statement above writes the general $k \ge 2$ versions of the three expansions (the source's Equations 37, 39 and 41); the source derives the $k = 2$ case first (its Equations 33 to 35), where the coefficients are $(2\alpha)$, $(\alpha)$ and $(\alpha)$ on $\mathrm{AvgGradInner}$.
- The analysis holds under [[A task gives a sequence of minibatch losses]] and [[The inner loop is k steps of plain SGD]]; the source notes that Adam rescales the gradients elementwise, which does not change the conclusions ([[nichol2018first]], Section 2).
- The three meta-gradients have the same two terms with different coefficients on each, the ratio of the $\mathrm{AvgGradInner}$ to the $\mathrm{AvgGrad}$ coefficient going MAML > FOMAML > Reptile. [[nichol2018first]] reports that the three perform similarly on [[Omniglot]] and Mini-ImageNet (its Section 6.1); [[finn2017model]] reports that its first-order approximation performs nearly as well as full MAML on MiniImagenet.