---
type: result
summary: Transformers trained on prompts from sparse linear functions, depth-4 decision trees and two-layer ReLU networks in-context learn those classes, matching Lasso, beating tree learning and matching a network trained on the examples.
rigor: empirical
provenance: published
source: "[[garg2022what]]"
locator: "Section 5 and Figure 5"
uses: ["[[In-context learning (definition)]]", "[[Transformers in-context learn linear functions as well as least squares]]"]
models: ["[[Linear regression]]", "[[Two-layer network]]"]
review: draft
---

Transformers trained from scratch on prompts from three further function classes, all with 20-dimensional Gaussian inputs, in-context learn those classes:

- **3-sparse linear functions.** The model nearly matches Lasso: at 5 in-context examples its error is $0.58$ against Lasso's $0.62$, and at 10 examples $0.09$ against $0.08$. Minimum-norm least squares does worse: the paper says the least squares estimator is no longer optimal in this setting, where one can perform better by leveraging sparsity, and its Figure 5(a) plots the model as significantly better than minimum-norm least squares.
- **Depth-4 decision trees.** In the arXiv versions the note quotes (v2 and v3), with 100 in-context examples the model's error is $0.12$, against $0.80$ for greedy tree learning and $0.62$ for gradient-boosted trees; the first arXiv version gives $1.03$ and $0.73$, and the published version reports only that the model does much better than both, with the numbers $0.12$ against $0.31$ for the sign-input baselines.
- **Two-layer ReLU networks with 100 hidden units.** The model matches a network of the same architecture trained on the in-context examples by gradient descent (the arXiv versions v2 and v3, from which the quote below is copied, give the error of both as $0.17$ at 100 examples; the first version gives $0.14$ and $0.11$; the published version states only that the two perform comparably). The same trained model also in-context learns linear functions, at a rate slower than least squares but comparable to a network trained on the examples.

```quote
We plot the performance of our model in Figure 5(a), and observe that it is also able to leverage sparsity, nearly matching the performance of Lasso. Our model achieves errors $0.58$ and $0.09$ while Lasso achieves errors $0.62$ and $0.08$ for $k=5$ and $10$ respectively.
[...]
In Figure 5(b), we show that Transformers can be trained to in-context learn this class, with performance much better than greedy tree learning and boosting (via XGBoost [Chen and Guestrin, 2016]).
With $k=100$ in-context examples, the Transformer achieves an error of $0.12$ whereas greedy learning achieves an error of $0.80$ and XGBoost achieves an error of $0.62$.
[...]
In Figure 5(c), we show that Transformers can be trained to in-context learn this class of functions.
[...]
Specifically, for $k=100$ in-context examples, both the Transformer and the neural network trained on in-context examples achieve an error of $0.17$.
```

## Method

Empirical. [[garg2022what]] describe the function distributions and the baselines in Section 5 and Appendix A.3, and the architecture and training in Appendix A.1 and A.2. Errors are normalized so that the estimator that always predicts zero has error one.

## Remarks

- The sparse linear model uses $d = 20$ inputs and three non-zero coordinates; the decision trees have depth 4 and 16 leaves; the two-layer networks have 100 hidden units and inputs of dimension 20.
- For decision trees the paper says that the space of efficient algorithms is not well understood and that it does not know the conditions under which the known heuristics work; it compares the model against greedy tree learning and XGBoost.
