---
type: assumption
summary: "The source evaluates the empirical mean squared error Hessian on one fixed network input whose squared Euclidean norm equals the input dimension."
axis: data
source: "[[iyer2023maximal]]"
locator: "Theorem 1 and Appendix H"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The empirical mean squared error is evaluated on a single fixed network input $x$, with $\lVert x\rVert^2$ equal to the input dimension (written $n_0$ in the source, and $d$ here). In the proof the source writes the effective loss Hessian for this single input and a scalar target $y$.

```quote
Fix $n_{0}\geq 1$ as well as $c,C>0$ and a network input $x$ satisfying $\left|\left|x\right|\right|^{2}=n_{0}$. Then, there exists a constant $C_{1}$, depending only on $c,C$ with the following property.
```

## Remarks

- The source writes the input dimension as $n_0$; here the wiki's symbol is $d$.
