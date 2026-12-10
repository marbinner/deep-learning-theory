---
type: definition
kind: quantity
summary: The smallest number by which the loss of a learning algorithm's output can change, in expectation, when one training example is replaced.
source: "[[hardt2016train]]"
locator: "Definition 2.1"
review: draft
---

The **uniform stability parameter** $\varepsilon_{\mathrm{stab}}(A,n)$ of a learning algorithm $A$ on $n$ training examples is the infimum of the numbers $\varepsilon \ge 0$ such that for all training samples $S$ and $S'$ of size $n$ that differ in at most one example, and every example $(x,y)$,

$$\sup_{x,\,y} \; \mathbb{E}_{A}\Bigl[ \ell\bigl(f(x; A(S)), y\bigr) - \ell\bigl(f(x; A(S')), y\bigr) \Bigr] \le \varepsilon ,$$

where the expectation is over the randomness of $A$ alone. An algorithm is called uniformly stable when this number is small; the parameter is a number that bounds how much the prediction on any example moves when one example of the training set is replaced.

```quote
We will denote by $\epsilon_{\mathrm{stab}}(A,n)$ the infimum over all
$\epsilon$ for which (2.3) holds. We will omit the tuple $(A,n)$ when
it is clear from the context.
```

> [!notation]
> - $\varepsilon_{\mathrm{stab}}(A,n)$ — the uniform stability parameter of the algorithm $A$ on $n$ examples.
> - $A$ — a learning algorithm: a map, possibly randomized, from a training sample to parameters.
> - $\varepsilon$ — a bound on the change of the loss when one example is replaced; the parameter is the smallest one.

## Remarks

- The source writes the parameter `ε` and its infimum `ε_stab(A,n)`, with the models described by a parameter vector `w` and the loss `f(w;z)`; the wiki writes the parameters $\theta$ and the loss $\ell(f(x;\theta), y)$, and keeps $\varepsilon_{\mathrm{stab}}$ for the parameter.
- The definition extends the uniform stability of Bousquet and Elisseeff to randomized algorithms by taking the expectation over the algorithm's own randomness; [[hardt2016train]] says that its notion differs from the existing ones in exactly that respect, in the sentences that introduce Definition 2.1.
- The parameter is a property of the algorithm and the number of examples, not of the data distribution: it bounds the change for every pair of samples and every example at once.
- The supremum over $(x,y)$ makes the bound uniform over the example at which the loss is measured, which is what lets it control the risk as well as the empirical risk; a bound that holds only on average over the example is weaker.