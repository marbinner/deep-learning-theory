---
type: result
summary: A model trained on prompts from only 10,000 distinct weight vectors still predicts far better than the best of those vectors would, so memorization of training prompts or functions cannot explain its in-context performance.
rigor: empirical
provenance: published
source: "[[garg2022what]]"
locator: "Section 3.1 and Appendix B.7"
assumes: ["[[Prompts from a linear function class]]"]
uses: ["[[Transformers in-context learn linear functions as well as least squares]]"]
models: ["[[Linear regression]]"]
review: draft
---

Train the model of [[Transformers in-context learn linear functions as well as least squares]] on prompts generated from a finite set of weight vectors, with fresh inputs at every step. With 10,000 distinct weight vectors, the best of the training vectors would give an expected normalized squared error of $0.505$ on fresh query inputs, while the model trained on those vectors reaches an error much smaller than that (the paper gives no number for it, only that it is much smaller, Figure 15). With the 32 million distinct vectors of the standard training run, the best one gives $0.216$, while the model's error is below $0.001$ with $2d$ in-context examples.

A test prompt is also very unlikely to resemble a training prompt: with $2d$ examples and $d = 20$, the prompt inputs alone lie in an 800-dimensional space.

```quote
Note that the probability of the model encountering a training prompt similar to the one used for testing is astronomically low—the prompt inputs alone lie in a 800-dimensional space when predicting with $2d$ in-context examples ($d=20$).
Moreover, even considering the possibility that the model encountered a similar weight vector during training cannot explain its performance.
That is, the model encounters 32 million random weight vectors during training and even using the best of these vectors would lead to an expected error of around $0.2$ (computed empirically, see Appendix B.7 for details).
However, the model is able to achieve an error of less than $0.001$ for a prompt with $2d$ in-context examples. Further, in Section 6, we show that the model is able to obtain a similar error even when trained on prompts generated using only $10,000$ distinct weight vectors, in which case the best weight vector seen during training would yield an even worse error of around $0.5$. Thus, the model cannot be relying on memorization of training prompts or weight vectors, and instead encodes an algorithm capable of in-context learning linear functions that are very different from those seen during training.
```

## Method

Empirical. [[garg2022what]] compute the error of the best training weight vector by sampling 500 query weight vectors and averaging over 20 draws of the training set, in Appendix B.7; the trained models with restricted sets of prompts and functions are in Appendix B.6.

## Remarks

- The calculation supposes the model could find, for each test prompt, the training weight vector that is best on the query distribution; the paper uses it to show that even this estimator has an error of $0.216$ ($32$ million vectors) or $0.505$ ($10,000$ vectors), against the model's own error below $0.001$.
- The result rules out one explanation of the performance. It does not identify the algorithm that replaces memorization.
