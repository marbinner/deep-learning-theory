---
type: result
summary: In a linear model, the closed form of the loss in the underparameterized regime and the closed form in the overparameterized one are related by exchanging the projection onto the features with the projection onto the training points.
rigor: proved
kind: theorem
provenance: published
source: "[[bahri2024explaining]]"
locator: "Section 2.4 and Appendix E"
assumes: ["[[Squared loss]]", "[[Exact minimizer of the training objective]]"]
independent-of: [architecture, initialization, data, target]
uses: ["[[Random features model (definition)]]", "[[The kernel spectrum sets the resolution-limited exponent]]"]
models: ["[[Random features model]]"]
about: ["[[Theory of neural scaling laws]]"]
review: draft
---

Consider the [[random features model (definition)]] with weights initialized at zero and trained to the minimum of the training objective: the fitted parameters are an exact minimizer of the training loss ([[Exact minimizer of the training objective]]), which for a model that is linear in its parameters is the minimum-norm least squares fit of the training data. Let the loss be the squared loss ([[Squared loss]]) and the model the random features model. The exact expression for the test loss in the underparameterized regime ($p \le n$, where $p$ is the number of parameters and $n$ the number of training examples) and the exact expression in the overparameterized regime ($n \le p$) are related by exchanging the projection onto the features with the projection onto the training points, and by exchanging the sum of the teacher features with the expectation over the data manifold. The exchange holds before any limit is taken, so the dependence of the loss on the parameter count and on the dataset size are related quite generally in linear feature models.

```quote
The underparameterized and overparameterized losses are directly related by exchanging the projection onto random features with the projection onto random training points. [...] Note, expression (S37) is also valid for overparameterized models and (S38) is valid for underparameterized models if the inverses are replaces with the Moore-Penrose pseudo-inverse. Also note, the two expressions can be related by exchanging the projections onto finite features with the projection onto the training dataset and the sums of teacher features with the expectation over the data manifold. This realizes the duality between dataset and features discussed above.
```

## Proof

In the source. The exact loss of the underparameterized model (S37) is written in terms of the covariance of the features and of the projection onto the student features; the exact loss of the overparameterized model (S38) is written in terms of the kernel of the features evaluated on the training points. The two expressions are exchanged by swapping the roles of the projection onto features and the projection onto the training points, with the Moore-Penrose pseudo-inverse standing in for the inverse where the matrix is singular. The exchange does not use any limit: it is an identity between the two closed forms (Appendix E, and Section F for examples outside the asymptotic regime).

## Remarks

- The exchange is an identity, not an asymptotic statement: it holds at every value of the two sizes, and the paper presents examples that exhibit the duality of the loss's dependence on model and dataset size outside the asymptotic regime (Appendix F, "Duality beyond asymptotics"). No condition on the regime is therefore assumed: the identity holds at proportional sizes as well as in the two hierarchies.
- The source notes that sample-wise [[Double descent]] is a concrete realization of this duality for a simple data distribution.
- The exchange is what makes the two resolution-limited exponents of [[The kernel spectrum sets the resolution-limited exponent]] equal: once the dataset dependence is derived, the parameter dependence follows by the same formula with the roles exchanged.
- The result is about a model that is linear in its parameters. In a network of finite depth the features change during training, and the two closed forms above are not exact; the source says that it expects the relation quite generally in linear feature models.
