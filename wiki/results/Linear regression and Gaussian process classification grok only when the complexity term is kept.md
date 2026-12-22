---
type: result
summary: A linear model and Gaussian process classifiers show delayed generalization when trained on error plus complexity, and no longer do when the complexity term is removed from the objective.
rigor: empirical
provenance: published
source: "[[miller2023grokking]]"
locator: "Sections 2.1.1 and 2.1.2, Figures 1 to 3; Appendices K.2, K.3 and L"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Adam]]", "[[L2 regularization (definition)]]", "[[Evidence lower bound]]"]
models: ["[[Linear regression]]"]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]", "[[Gaussian processes]]"]
supports: ["[[Grokking occurs when complex solutions are easier to reach than the simple ones regularisation favours]]", "[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]"]
review: draft
---

Two kinds of model that are not neural networks show [[grokking]] in validation accuracy when their objective is a data fit plus a complexity term, and do not show it when the complexity term is removed.

- **A linear model.** It has one informative and three misleading features, two training points and an initialization that favours the misleading features. It is fitted by [[Stochastic gradient descent (definition)|stochastic gradient descent]] to a squared error plus a weight penalty, and the sign of its output is taken as the class. Between about 20 and 1,000 epochs validation accuracy is well below training accuracy; around 2,000 epochs the two are close. Without the penalty there is no grokking in 1,000,000 epochs.
- **Gaussian process classifiers** with a radial basis function kernel, trained with [[Adam]] on a variational [[evidence lower bound]]. They grok on the sign of a single number and on the parity of 3 bits among 37 noise inputs. Without the complexity term of the bound they do not.

```quote
This satisfies our definition of grokking, although the validation accuracy did not always reach $100\%$ in every case. [...] For both GP learning scenarios we also completed experiments without the complexity term arising under the variational approximation. The results of these experiments, namely a lack of grokking, can be seen in Appendix L. [...] If we remove the weight penalty term used for optimisation of the linear model, we do not see grokking even after 1,000,000 epochs of optimisation.
```

## Method

The linear model sees an input, its square, its cube and the sine of 100 times the input; the target is 0.3 times the input. The three misleading weights start at 0.9 and the useful one at 0.0005. The penalty is that of a Gaussian prior with mean zero and variance 0.5. The Gaussian process classifiers use a Bernoulli likelihood, and training changes the length scale and the amplitude of the kernel together with the approximate posterior. All curves are means over five seeds, which vary the data and, for the Gaussian processes, also the initialization.

## Remarks

- The authors say that the linear model needed "a very specific set of circumstances" to grok, and that its validation accuracy did not reach 100% in every case. The Gaussian process on the sign task does not reach 100% either.
- In the linear model the classes are thresholds on a regression output, and the text describes the delay in accuracy only. The delay in the text is therefore one of a thresholded quantity.
- In the Gaussian process classifiers the measured complexity shows no clear relation to grokking, because the approximation and the prior change together (Section 4.1 and Appendix O). The evidence there is the removal of the term, not the course of the complexity.
- In a third setting, Gaussian process regression of a sine wave with the exact marginal likelihood, only one of three starting points leads to grokking: the one with low error and high complexity (Section 2.3.1, Figure 5).
- The authors proposed [[Grokking occurs when complex solutions are easier to reach than the simple ones regularisation favours]] to explain these observations, so that grokking occurs in these models is no independent test of it. That grokking disappears without the complexity term is their own check, and it could have failed.
- For [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]] only the linear model counts. With the penalty, the weights on its misleading features shrink slowly during training (Appendix K.2), as that explanation predicts. The dependence of the delay on the strength of the penalty is not reported.
