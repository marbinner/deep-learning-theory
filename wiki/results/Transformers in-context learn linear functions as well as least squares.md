---
type: result
summary: A 12-layer transformer trained from scratch on prompts from 20-dimensional linear functions predicts as well as the minimum-norm least squares estimator fitted to the same in-context examples.
rigor: empirical
provenance: published
source: "[[garg2022what]]"
locator: "Section 3.1 and Figure 2"
assumes: ["[[Prompts from a linear function class]]"]
uses: ["[[In-context learning (definition)]]", "[[Minimum-norm least squares estimator]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume [[prompts from a linear function class]] with $d = 20$, and train a transformer from scratch on those prompts: 12 layers, 8 attention heads, 256-dimensional embeddings and 9.5 million parameters, with squared error, batch size 64 and 500,000 steps. The model is trained to predict every $f^\star(x_i)$ from the preceding examples.

On new prompts from the same distribution, the model's normalized squared error $(M(P) - w^\top x_{\text{query}})^2/d$ is close to that of the [[minimum-norm least squares estimator|least squares estimator]] fitted to the same in-context examples, at every number of examples. With $k = d$ examples the least squares error is zero and the model's error is $0.02$; with $k = 2d$ examples the model's error is $0.0006$. The nearest-neighbour and averaging baselines are far worse.

## Method

Empirical. [[garg2022what]] give the architecture in Appendix A.1, the training procedure in Appendix A.2 and the baselines in Appendix A.3; the comparison is Figure 2, averaged over 1280 prompts.

## Remarks

- The error is normalized by the dimension $d$, so that zero is perfect prediction and one is the error of the estimator that always predicts zero.
- The result does not say which algorithm the trained model implements. The model matches the least squares predictor in its outputs, and the paper reads this as the model encoding "an algorithm capable of in-context learning linear functions"; it does not claim the model computes the least squares solution.
- The experiment is at 20 dimensions, with a model of 9.5 million parameters trained for a fixed budget. The paper does not claim the same for larger models or for language data.
