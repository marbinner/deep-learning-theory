---
type: result
summary: "In a diagonal linear network, Alternating Gradient Flows reproduces pointwise, as the initialization scale vanishes, the sequence of iterates and jump times of the saddle-to-saddle algorithm of Pesme and Flammarion."
rigor: proved
kind: theorem
provenance: published
source: "[[kunin2025alternating]]"
locator: "Theorem 3.1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Inputs in general position]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[Diagonal linear network (definition)]]"]
independent-of: [target, regime]
models: ["[[Diagonal linear network]]"]
about: ["[[Learning order from the data distribution]]"]
review: draft
---

Consider a [[Diagonal linear network (definition)|diagonal linear network]] $\beta = u \odot v$ with parameters $\theta_i = (u_i, v_i)$, trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] with inputs in [[Inputs in general position|general position]], initialized at $\theta_i(0) = (\sqrt{2}\alpha, 0)$ so that the predictor starts at zero and the side of the factorization starts at [[Initialization at a vanishing scale|scale]] $\alpha$. Let $(\beta_{\mathrm{AGF}}, t_{\mathrm{AGF}})$ be the sequence of iterates and jump times produced by Alternating Gradient Flows, in which dormant neurons maximize a utility measuring correlation with the residual and active neurons minimize the loss, and let $(\beta_{\mathrm{PF}}, t_{\mathrm{PF}})$ be the sequence produced by Algorithm 1 of Pesme and Flammarion. Then, as $\alpha \to 0$, $(\beta_{\mathrm{AGF}}, t_{\mathrm{AGF}}) \to (\beta_{\mathrm{PF}}, t_{\mathrm{PF}})$ pointwise: Alternating Gradient Flows converges to the same saddle-to-saddle trajectory as the limiting process of gradient flow.

```quote
#### Theorem 3.1 .

Let $(\beta_{\text{AGF}},t_{\text{AGF}})$ and $(\beta_{\text{PF}},t_{\text{PF}})$ be the sequences produced by AGF and Algorithm 1 of Pesme and Flammarion [18], respectively.
Then, $(\beta_{\text{AGF}},t_{\text{AGF}})\to\left(\beta_{\text{PF}},t_{\text{PF}}\right)$ pointwise as $\alpha\to 0$.
```

> [!notation]
> - $\beta$ — the predictor coefficient vector $u \odot v$, written as the product of two weight vectors $u$ and $v$; $\beta_{\mathrm{AGF}}$ is the sequence produced by Alternating Gradient Flows and $\beta_{\mathrm{PF}}$ that of Algorithm 1 of Pesme and Flammarion.
> - $u$, $v$ — the two weight vectors of the diagonal linear network, whose element-wise product is $\beta$.
> - $t_{\mathrm{AGF}}$, $t_{\mathrm{PF}}$ — the jump-time sequences produced by Alternating Gradient Flows and by Algorithm 1 of Pesme and Flammarion.

## Proof

In [[kunin2025alternating]], Appendix C. The proof uses the asymptotic identity $\log\cosh(x) \to |x|$ as $|x| \to \infty$, which makes the accumulated utility of Alternating Gradient Flows converge to the absolute value of the accumulated gradient integral $S_i(t)$ that drives the algorithm of Pesme and Flammarion, with the unspecified sign matching the boundary sign of that algorithm.

## Remarks

- The theorem transfers to gradient flow because the algorithm of Pesme and Flammarion characterizes the limiting saddle-to-saddle trajectory of gradient flow in diagonal linear networks as $\alpha \to 0$ (Section 3).
- The source states that the correspondence between Alternating Gradient Flows and gradient flow is open in general and may fail outside the settings it analyzes (Section 6).
- The learning rate in this setting is $\eta_\alpha = -\log(\sqrt{2}\alpha)$; the source rescales time so that the jump times remain finite as $\alpha \to 0$.
