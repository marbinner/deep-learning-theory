---
type: result
summary: A 12-layer transformer trained from scratch on prompts from 20-dimensional linear functions predicts with an error comparable to the least squares estimator on the same in-context examples, at every number of examples considered.
rigor: empirical
provenance: published
source: "[[garg2022what]]"
locator: "Section 3.1 and Figure 2"
assumes: ["[[Prompts from a linear function class]]"]
uses: ["[[In-context learning (definition)]]", "[[Minimum-norm least squares estimator]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume [[prompts from a linear function class]] with $d = 20$, and train a transformer from scratch on those prompts: 12 layers, 8 attention heads, 256-dimensional embeddings and 9.5 million parameters in the arXiv version the note quotes (v3); the first two arXiv versions and the published version say 22.4 million — with squared error, batch size 64 and 500,000 steps. The model is trained to predict every $f^\star(x_i)$ from the preceding examples.

On new prompts from the same distribution, the model's normalized squared error $(M(P) - w^\top x_{\text{query}})^2/d$ is comparable to that of the [[minimum-norm least squares estimator|least squares estimator]] fitted to the same in-context examples, at every number of examples the paper considers. With $k = d$ examples the least squares error is zero and the model's error is $0.02$; with $k = 2d$ examples the model's error is $0.0006$. The nearest-neighbour and averaging baselines are far worse.

```quote
We show the in-context learning ability of the resulting model along with the relevant baselines in Figure 2.
The trained Transformer is able to in-context learn the class of linear functions with respect to the prompt distribution specified above,
performing comparably to the optimal least squares estimator for any number of in-context examples considered.
[...]
We plot the normalized squared error of the Transformer $((M(P)-w^{\top}x_{\text{query}})^{2}/d)$, along with the relevant baselines, as a function of the number of in-context examples.
Transformer’s error decreases at a rate comparable to least squares.
When the number of in-context examples reaches the problem dimension $d$ (here 20), least squares achieves $0$ error while the Transformer achieves an error of $0.02$, improving to $0.0006$ at $2d$ in-context examples.
```

## Method

Empirical. [[garg2022what]] give the architecture in Appendix A.1, the training procedure in Appendix A.2 and the baselines in Appendix A.3; the comparison is Figure 2, averaged over 1280 prompts.

## Remarks

- The error is normalized by the dimension $d$, so that zero is perfect prediction and one is the error of the estimator that always predicts zero.
- The result does not say which algorithm the trained model implements. The model matches the least squares predictor in its outputs, and the paper reads this as the model encoding "an algorithm capable of in-context learning linear functions"; it does not claim the model computes the least squares solution.
- The experiment is at 20 dimensions, with a model of 9.5 million parameters in the version the note quotes (22.4 million in the published version) trained for a fixed budget. The paper does not claim the same for larger models or for language data.
