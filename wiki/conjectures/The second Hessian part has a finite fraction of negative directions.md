---
type: conjecture
summary: The limiting spectrum of the second part of the Hessian has a finite fraction of negative eigenvalues for generic architectures and datasets.
status: open
provenance: published
source: "[[spigler2020jamming]]"
locator: "Section 2, discussion of Equation 7"
assumes: ["[[Inputs uniform on the sphere]]", "[[Exact minimizer of the training objective]]", "[[Hinge loss]]", "[[Proper initialization leads to zero loss]]"]
independent-of: [target]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Jamming transition in neural networks]]"]
review: draft
---

Let the network have $N$ parameters and fit $P$ examples. Write the Hessian at a minimum as $H = H_{\mathrm{0}} + H_{\mathrm{p}}$, where $H_{\mathrm{p}}$ is the part proportional to the loss, and let $N_-$ be its number of negative eigenvalues. **The fraction of negative eigenvalues $C_0 = N_-/N$ stays finite as $N, P \to \infty$ at any fixed ratio $P/N$, for generic architectures and datasets.** The source measures $C_0 = 1/2$ for rectified linear units and, for hyperbolic tangent at jamming and at the end of training, $C_0 \approx 0.43$, so the constant is not universal. The numerical support is for rectified linear units and hyperbolic tangent on random data on the sphere and on MNIST, at an [[Exact minimizer of the training objective|exact minimizer]] of the [[Hinge loss]] reached from a [[Proper initialization leads to zero loss|proper initialization]].

```quote
We conjecture that in general the limiting spectrum of $H_{p}$ as $N,P\rightarrow\infty$ (for any fixed ratio $P/N$) has a finite fraction $C_{0}=N_{-}/N$ of negative eigenvalues for generic architectures and datasets. In [17] we observed $C_{0}=1/2$ for the ReLU activation function as expected, for tanh activation functions at jamming and at the end of training we found $C_{0}\approx 0.43$. Thus, $C_{0}$ is not universal.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $C_0$ — the fraction of negative eigenvalues of the second part of the Hessian of the loss.
> - $N_-$ — the number of negative eigenvalues of the second part of the Hessian.
> - $H_{\mathrm{0}}$ — the first part of the Hessian, the sum over unsatisfied examples of the outer product of the gradient of the overlap with itself.
> - $H_{\mathrm{p}}$ — the second part of the Hessian, the sum over unsatisfied examples of the overlap times the Hessian of the output.

## Remarks

The source supports the conjecture numerically for rectified linear units and hyperbolic tangent activations, on random data and on MNIST, both at initialization and at the end of training, and gives a non-rigorous argument for the symmetry of the spectrum of $H_{\mathrm{p}}$ for rectified linear units and random data. The conjecture is what makes the location of the transition, $N^\star(P) \le P/C_0$, a prediction rather than a measurement.
