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

Train the model of [[Transformers in-context learn linear functions as well as least squares]] on prompts generated from a finite set of weight vectors, with fresh inputs at every step. With 10,000 distinct weight vectors, the best of the training vectors would give an expected normalized squared error of $0.505$ if the model returned it, and the trained model's error is much smaller. With the 32 million distinct vectors of the standard training run, the best one gives $0.216$, while the model's error is below $0.001$ with $2d$ in-context examples.

A test prompt is also very unlikely to resemble a training prompt: with $2d$ examples and $d = 20$, the prompt inputs alone lie in an 800-dimensional space.

## Method

Empirical. [[garg2022what]] compute the error of the best training weight vector by sampling 500 query weight vectors and averaging over 20 draws of the training set, in Appendix B.7; the trained models with restricted sets of prompts and functions are in Appendix B.6.

## Remarks

- The calculation gives the model the benefit of the doubt: it assumes the model could find, for each test prompt, the training weight vector that is best on the query distribution. Even then the error is large.
- The result rules out one explanation of the performance. It does not identify the algorithm that replaces memorization.
