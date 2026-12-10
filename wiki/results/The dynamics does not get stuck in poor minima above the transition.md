---
type: result
summary: In the over-parametrized regime the dynamics does not get stuck in poor minima, because there are not enough constraints to form them; the bounds are N star at most P over C zero, and at most 4 P for rectified linear units.
rigor: heuristic
provenance: published
source: "[[spigler2020jamming]]"
locator: "Section 2, Equations 8 to 12"
assumes: ["[[Hinge loss]]", "[[Inputs uniform on the sphere]]", "[[Exact minimizer of the training objective]]", "[[Output sensitive to every weight]]", "[[Proper initialization leads to zero loss]]"]
independent-of: [target]
shows: []
quantity: ["[[Number of parameters needed to fit the data]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the training inputs be [[Inputs uniform on the sphere|uniform on the sphere]] of radius $\sqrt d$, the labels random $\pm 1$, and the fitted weights an [[Exact minimizer of the training objective|exact minimizer]] of the [[Hinge loss]] of a fully connected network whose output is [[Output sensitive to every weight|sensitive to every weight]], and suppose [[The second Hessian part has a finite fraction of negative directions]]. **In the over-parametrized regime the dynamics does not get stuck in minima at a finite loss, because the number of constraints is too small to hamper minimization; one cannot get stuck in a bad minimum for $N \ge P/C_0$, so the transition satisfies $N^\star(P) \le P/C_0$, and for rectified linear units, with the cusp fraction $\beta \in (0.21, 0.25)$ and $C_0 = 1/2$, the bounds are $N_\Delta \ge N/4$ and $N^\star \le 4P$.**

```quote
Not getting stuck in local minima: In the over-parametrized regime, the dynamics does not get stuck in local minima at finite loss value because the number of constraints to satisfy is too small to hamper minimization. [...] For a smooth activation function we predict that one cannot get stuck in a bad minimum for $N\geq P/C_{0}$, implying in particular that $N^{*}\leq P/C_{0}$ where $C_{0}$ is a constant. We obtain a less demanding bound for ReLU activation functions due to the presence of cusps in the landscape, a situation for which we expect $C_{0}=1/2$.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $N^\star$ — the number of parameters at which the loss obtained after training approaches zero as $N$ is increased: the location of the transition; for smaller $N$ the loss stalls at a positive value.
> - $\Delta$ — the overlap of one training example, $\varepsilon$ minus the label times the output.
> - $\varepsilon$ — the margin the [[Hinge loss]] asks of every example.
> - $C_0$ — the fraction of negative eigenvalues of the second part of the Hessian of the loss.
> - $N_-$ — the number of negative eigenvalues of the second part of the Hessian.
> - $\beta$ — the fraction of directions in parameter space along which the loss has a cusp at the transition, $N_c/N^\star$.
> - $c$ — an index: the number of directions in parameter space along which the loss has a cusp is $N_c$.

## Derivation

At a minimum with positive training loss, the first part of the Hessian $H_{\mathrm{0}}$ has a zero space spanned by the gradients of the $N_\Delta$ unsatisfied examples, and the second part $H_{\mathrm{p}}$ has $N_-$ negative eigenvalues. Stability requires the two spaces to intersect trivially, which bounds $N_\Delta$ from below by $N_-$; with $N_- = C_0 N$ and the cusp fraction $\beta$, this gives the bounds above. The source states the argument in Section 2, equations 8 to 12, and the looser bound for rectified linear units in its Section 5.

## Remarks

The argument is heuristic: it assumes the fraction of negative eigenvalues stays finite, which the source states as a conjecture, and it assumes the effective number of degrees of freedom equals the number of parameters. For random data $N^\star(P)$ scales linearly with $P$, so the bound is tight; for structured data it appears to scale sub-linearly, and predicting the curve $N^\star(P)$ is left open.
