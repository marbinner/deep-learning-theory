---
type: result
summary: Transformers trained on prompts from sparse linear functions, depth-4 decision trees and two-layer ReLU networks in-context learn those classes, matching Lasso, beating tree learning and matching a network trained on the examples.
rigor: empirical
provenance: published
source: "[[garg2022what]]"
locator: "Section 5 and Figure 5"
uses: ["[[In-context learning (definition)]]", "[[Transformers in-context learn linear functions as well as least squares]]"]
models: ["[[Linear regression]]"]
review: draft
---

Transformers trained from scratch on prompts from three further function classes, all with 20-dimensional Gaussian inputs, in-context learn those classes:

- **3-sparse linear functions.** The model nearly matches Lasso: at 5 in-context examples its error is $0.58$ against Lasso's $0.62$, and at 10 examples $0.09$ against $0.08$. Minimum-norm least squares does worse, because it does not use the sparsity.
- **Depth-4 decision trees.** With 100 in-context examples the model's error is $0.12$, against $0.80$ for greedy tree learning and $0.62$ for gradient-boosted trees.
- **Two-layer ReLU networks with 100 hidden units.** The model matches a network of the same architecture trained on the in-context examples by gradient descent: at 100 examples both have error $0.17$. The same trained model also in-context learns linear functions, at a rate slower than least squares but comparable to a network trained on the examples.

## Method

Empirical. [[garg2022what]] describe the function distributions and the baselines in Section 5 and Appendix A.3, and the architecture and training in Appendix A.1 and A.2. Errors are normalized so that the estimator that always predicts zero has error one.

## Remarks

- The sparse linear model uses $d = 20$ inputs and three non-zero coordinates; the decision trees have depth 4 and 16 leaves; the two-layer networks have 100 hidden units and inputs of dimension 20.
- For decision trees the paper says that the space of efficient learning algorithms is not well understood, so there is no algorithm to compare the model against beyond the heuristics.
