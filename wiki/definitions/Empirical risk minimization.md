---
type: definition
kind: procedure
summary: The procedure that returns a function of the class with the smallest average loss on the training sample.
aliases: [ERM]
axis: algorithm
source: "[[vonluxburg2008statistical]]"
locator: "Section 4"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

An **empirical risk minimizer** over a function class $\mathcal{F}$ for a loss $\ell$ is a function $f_n \in \mathcal{F}$ that minimizes the empirical risk on the training sample,

$$f_n \in \arg\min_{f \in \mathcal{F}} \hat R(f).$$

**Empirical risk minimization** is the procedure that returns such a minimizer.

```quote
That is, given some training data $(X_{1},Y_{1}),...,(X_{n},Y_{n})$, a
function space $\mathcal{F}$ to work with, and a loss function $\ell$,
we define the classifier $f_{n}$ as the function [...] This approach is called the empirical risk minimization induction
principle, abbreviated by ERM.
```

## Remarks

- The source writes the empirical risk as $R_{\mathrm{emp}}(f)$; this wiki writes it $\hat R(f)$.
- A minimizer need not be unique, and the definition asks for no rule that selects among minimizers. A statement about the risk of the returned function therefore has to hold for every minimizer, or the algorithm has to be specified further.
