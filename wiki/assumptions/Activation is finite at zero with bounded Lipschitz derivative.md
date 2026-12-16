---
type: assumption
summary: The activation is finite at zero, its derivative is bounded, and its derivative is Lipschitz.
axis: architecture
source: "[[lucas2021analyzing]]"
locator: "Appendix D.1, assumption 4"
review: draft
---

The activation $\varphi$ satisfies

$$|\varphi(0)| < \infty, \qquad \lVert \varphi' \rVert_\infty < \infty, \qquad \sup_{z \ne z'} \frac{|\varphi'(z) - \varphi'(z')|}{|z - z'|} < \infty .$$

```quote
The activation function, $\phi$, in the network satisfies the following,

$$|\phi(0)|<\infty,\>\>\|\phi^{\prime}\|_{\infty}<\infty,\>\>\sup_{\mathbf{x}\neq\tilde{\mathbf{x}}}\frac{|\phi^{\prime}(\mathbf{x})-\phi^{\prime}(\tilde{\mathbf{x}})|}{\mathbf{x}-\tilde{\mathbf{x}}}<\infty$$
```

> [!notation]
> - $z, z'$ — real inputs to the activation; the source writes them `\mathbf{x}` and `\tilde{\mathbf{x}}`.

## Remarks

- This is condition 4 of [[lucas2021analyzing]], Appendix D.1; the source writes the activation `\phi` and this wiki writes it $\varphi$.
- It asks only for a bounded derivative that is Lipschitz, not for higher derivatives.
