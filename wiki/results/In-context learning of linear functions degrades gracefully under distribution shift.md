---
type: result
summary: The transformer tracks least squares on noisy outputs away from interpolation, across orthants, and when the query is orthogonal to or equals an example; a skewed covariance makes it plateau, and scaled inputs make it much less accurate.
rigor: empirical
provenance: published
source: "[[garg2022what]]"
locator: "Section 4 and Appendix B.2"
assumes: ["[[Prompts from a linear function class]]"]
uses: ["[[Transformers in-context learn linear functions as well as least squares]]"]
models: ["[[Linear regression]]"]
review: draft
---

The model of [[Transformers in-context learn linear functions as well as least squares]], trained on 20-dimensional linear functions, is evaluated on prompts that differ from the training distribution. Its error degrades; in the settings the paper shows against least squares — skewed covariance, noisy outputs, different orthants — it stays close to that estimator, and for the two query-mismatch settings the paper gives the optimal error instead:

- **Skewed input covariance.** Inputs are drawn from a Gaussian whose $i$-th eigenvalue is proportional to $1/i^2$. The model matches least squares until 10 in-context examples and then plateaus; the paper calls the model not perfectly robust to this mismatch, but it still has less than half the error of the nearest-neighbour baseline in most cases.
- **Inputs in a random 10-dimensional subspace.** The error is $0.036$, $0.0014$ and $0.00057$ at 10, 20 and 40 examples.
- **Noisy outputs.** With noise of variance one added to each example, the model tracks least squares when the number of examples is not close to $d$, and it shows the [[Double descent|double descent]] curve that the least squares estimator also shows.
- **Different orthants.** The in-context inputs lie in one orthant and the query input in another. The error is $0.062$ and $0.004$ at 20 and 40 examples, against $0.02$ and $0.0006$ on standard prompts.
- **Query orthogonal to the examples.** There is no information about the query in the examples; the optimal error is $1$, and the model predicts close to zero and reaches it.
- **Query equal to an example.** The optimal error is zero, since one of the in-context examples already is the query's answer; the model's error is $0.001$, $0.001$ and $0.0005$ at 10, 20 and 40 examples.

Scaling the prompt inputs by a factor of three degrades the model the most of the scalings the paper reports: at 40 examples the model's error is $0.58$ with scaled inputs and $0.0278$ with scaled weights, against $0.0006$ at the original scale; the paper says the model is relatively robust to scaling the weight vector.

```quote
We describe each such prompt structure below and present a subset of the results in Figure 4 (see Appendix B.2 for additional details and full results).
Overall, the model performs reasonably accurate in-context learning with respect to these prompt distributions, indicating that it has indeed learnt to perform linear regression to some generality.
[...]
In all cases, the model error degrades gracefully and remains close to that of the least squares estimator, indicating that its in-context learning ability extrapolates beyond the training distribution.
```

## Method

Empirical. [[garg2022what]] describe each prompt distribution in Section 4 and Appendix B.2; the input norms are normalized to the training norm except in the scaling experiment.

## Remarks

- The result does not say that the model is robust without qualification: the skewed covariance makes the error plateau, and scaling the inputs far from the training range makes it much less accurate.
- The models were trained on noiseless prompts. In the noisy setting the paper says the optimal estimator is least squares with an appropriate $\ell_2$ regularizer, and that the model cannot be expected to have learned it.
