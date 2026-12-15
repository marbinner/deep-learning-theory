---
type: assumption
summary: The neural tangent kernel of the deep ReLU network is larger in expectation on pairs of inputs of the same class than on pairs of inputs of different classes, by a fixed positive gap.
axis: data
source: "[[zhu2023benign]]"
locator: "Assumption 2"
review: draft
---

For two different data samples $(x_1, \tilde y_1), (x_2, \tilde y_2)$ drawn from the clean distribution, the neural tangent kernel $K_{\mathrm{NTK}}$ satisfies

$$\mathbb{E}\bigl[K_{\mathrm{NTK}}(x_1, x_2) \mid \tilde y_1 = \tilde y_2\bigr] - \mathbb{E}\bigl[K_{\mathrm{NTK}}(x_1, x_2) \mid \tilde y_1 \ne \tilde y_2\bigr] \ge C_{\mathrm{N}} > 0,$$

where $C_{\mathrm{N}}$ is the kernel separation of the two classes.

```quote
For two different data sample $(\bm{x}_{1},\widetilde{y}_{1}),(\bm{x}_{2},\widetilde{y}_{2})\sim\widetilde{P}$, The NTK kernel defined in Eq. 3 satisfies that:

$$\begin{split}&\mathbb{E}_{(\bm{x}_{1},\widetilde{y}_{1}),(\bm{x}_{2},\widetilde{y}_{2})\sim\widetilde{P}}\big[K_{\tt NTK}(\bm{x}_{1},\bm{x}_{2})|\widetilde{y}_{1}=\widetilde{y}_{2}\big]\\
-&\mathbb{E}_{(\bm{x}_{1},\widetilde{y}_{1}),(\bm{x}_{2},\widetilde{y}_{2})\sim\widetilde{P}}\big[K_{\tt NTK}(\bm{x}_{1},\bm{x}_{2})|\widetilde{y}_{1}\neq\widetilde{y}_{2}\big]\\
\geq&C_{N}>0\,.\end{split}$$
```

> [!notation]
> - $K_{\mathrm{NTK}}$ — the neural tangent kernel of the network; the source writes it `K_{\tt NTK}`.
> - $C_{\mathrm{N}}$ — the kernel separation: the gap in expectation of the neural tangent kernel between pairs of the same class and pairs of different classes; the source writes it `C_{N}`.
> - $\tilde y$ — the clean label, before the flip; the source writes it `\widetilde{y}`.

## Remarks

- This is Assumption 2 of [[zhu2023benign]]; its Theorem 1 holds under it together with Assumption 1, the boundedness of the inputs.
- The assumption states that the neural tangent kernel, as a similarity of two data points, is larger on pairs of the same class than on pairs of different classes, in expectation. The source verifies it empirically on MNIST and gives a two-layer example over a uniform distribution inside a multidimensional sphere with $C_{\mathrm{N}} = \Theta(1/\sqrt d)$ (Section 3.2 and Appendix B).
- The source writes the kernel as `K_{\tt NTK}` and the separation as `C_{N}`; this wiki writes them $K_{\mathrm{NTK}}$ and $C_{\mathrm{N}}$.