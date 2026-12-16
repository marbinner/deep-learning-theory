---
type: result
summary: "In a message-passing network with residual and aggregation weights, zero-preserving Lipschitz activation and bounded weight norms, a quadratic loss has gradients decaying exponentially with depth when c_phi mu (c_r + c_a) < 1."
rigor: proved
kind: theorem
provenance: published
source: "[[digiovanni2023oversquashing]]"
locator: "Theorem 4.2"
assumes: ["[[Message-passing network with residual and aggregation weights]]", "[[Quadratic loss for message-passing gradient bounds]]"]
independent-of: [data, target, initialization, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
supports: ["[[A topology-dependent distance threshold for message-passing networks]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

Let a [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]] have graph shift operator $A = D^{-1/2} A_0 D^{-1/2}$, where $A_0$ is the adjacency matrix of $G$ and $D$ its degree matrix, depth $L$, activation $\varphi$ with Lipschitz constant $c_{\varphi}$ and $\varphi(0) = 0$, and weight matrices whose spectral norms are bounded by $\mu > 0$. Under the [[Quadratic loss for message-passing gradient bounds|quadratic loss]] $\mathcal{L}$, for every weight $\theta$ entering a layer $k$ there is a constant $C > 0$ independent of $L$ such that

$$\left\lvert \frac{\partial \mathcal{L}}{\partial \theta} \right\rvert \le C \big(c_{\varphi} \mu (c_{\mathrm{r}} + c_{\mathrm{a}})\big)^{L-k} \Big(1 + \big(c_{\varphi} \mu (c_{\mathrm{r}} + c_{\mathrm{a}})\big)^{L}\Big).$$

In particular, if $c_{\varphi} \mu (c_{\mathrm{r}} + c_{\mathrm{a}}) < 1$, then the gradients of the loss decay to zero exponentially with $L$. Added depth therefore does not remove over-squashing without eventually making the gradients vanish.

> [!notation]
> - $A_0$ — the adjacency matrix of $G$.
> - $D$ — the degree matrix of $G$, diagonal with the node degrees.
> - $\mu$ — the maximal spectral norm of the weight matrices; the source writes it `\mu`.
> - $c_{\varphi}$ — the Lipschitz constant of the activation $\varphi$; the source writes it `c_{\sigma}`.
> - $C$ — a positive constant independent of the depth.

```quote
Consider an $\mathsf{MPNN}$ as in Eq. (2) for $m$ layers with a quadratic loss $\mathcal{L}$. Assume that (i) $\sigma$ has Lipschitz constant $c_{\sigma}$ and $\sigma(0)=0$, and (ii) weight matrices have spectral norm bounded by $\mu>0$. Given any weight $\theta$ entering a layer $k$, there exists a constant $C>0$ independent of $m$, such that
$\displaystyle\left|\frac{\partial\mathcal{L}}{\partial\theta}\right|$
$\displaystyle\leq C\left(c_{\sigma}\mu(c_{\mathsf{r}}+c_{\mathsf{a}})\right)^{m-k}\left(1+\left(c_{\sigma}\mu(c_{\mathsf{r}}+c_{\mathsf{a}})\right)^{m}\right).$
(6)
In particular, if $c_{\sigma}\mu(c_{\mathsf{r}}+c_{\mathsf{a}})<1$, then the gradients of the loss decay to zero exponentially fast with $m$.
```

## Proof

The source proves a sharper statement in Appendix C.1 (Theorem C.2). It differentiates the layered computation with respect to a weight in layer $k$, bounds each layer's Jacobian using the Lipschitz constant and the spectral norm of the message-passing matrix, whose spectral norm is $c_{\mathrm{r}} + c_{\mathrm{a}}$, and sums the geometric factors over layers, yielding the two powers of $c_{\varphi}\mu(c_{\mathrm{r}}+c_{\mathrm{a}})$ and the constant $C$.

## Remarks

The source sets the graph shift operator to the normalized adjacency $A = D^{-1/2} A_0 D^{-1/2}$ in Section 4.1 before Theorems 4.1 and 4.2, and its proof uses that the largest eigenvalue of this matrix is $1$. It writes the depth as `m`, the width as `p`, the activation as `\sigma` and the activation's Lipschitz constant as `c_{\sigma}`; this note writes $L$, $m$, $\varphi$ and $c_{\varphi}$. The width does not appear explicitly in the bound after the weight matrices are bounded in spectral norm, and the source says the bound hides the dependence on the graph because the spectral norm of the graph matrix is $c_{\mathrm{r}} + c_{\mathrm{a}}$; it reserves more general graph shift operators for future work. The theorem assumes a quadratic loss only, and it gives sufficient conditions for exponential decay rather than a necessary condition.
