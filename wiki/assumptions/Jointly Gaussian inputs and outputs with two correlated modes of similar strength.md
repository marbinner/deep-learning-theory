---
type: assumption
summary: "Inputs and two outputs are jointly Gaussian with mean zero, the inputs are white, and the covariance of outputs and inputs has the singular values 0.9 and 0.8."
axis: [data, target]
source: "[[ersoy2026noise]]"
locator: "Appendix A"
implies: ["[[Whitened Gaussian inputs]]"]
review: draft
---

An example is an input and an output with two entries, drawn together from a Gaussian distribution with mean zero. The inputs have the identity as their covariance. The covariance of outputs and inputs has two nonzero singular values, $0.9$ and $0.8$, called the strong and the weak mode. The best prediction of the output is linear in the input, with these two singular values, and it has an error that no model can remove.

```quote
Training and test data each consist of $N=512$ samples drawn from a zero-mean multivariate Gaussian over the joint input–output space. The data covariance has $d=2$ non-zero singular values $\eta_{1}=0.9$, $\eta_{2}=0.8$ with $\Sigma_{xx}=\mathbf{I}$.
```
