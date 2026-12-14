---
type: result
summary: Epoch-wise double descent in early-stopped networks is a superposition of bias-variance tradeoffs across the layers, not a sign that training time controls the effective model complexity.
rigor: proved
kind: theorem
provenance: published
source: "[[heckel2020early]]"
locator: "Sections 2 and 3, Theorems 1 and 2"
assumes: ["[[Linear model with additive noise]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Early stopping of an iterative algorithm]]", "[[Stepsizes bounded by the feature variances]]", "[[Widths of a two-layer network above a polynomial in the sample size]]", "[[Initialization scales of a two-layer network bounded by the Gram matrix]]", "[[Inputs of unit norm with bounded labels]]"]
contradicts: ["[[Generalized double descent hypothesis]]"]
shows: ["[[Double descent]]"]
about: ["[[Double descent]]"]
models: ["[[Linear regression]]", "[[Two-layer network]]"]
review: draft
---

Under [[early stopping of an iterative algorithm|early stopping]], the risk of a network trained by [[gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]] can trace a [[double descent]] curve in the number of epochs, and when it does the source gives a different account of it than the one that reads the training time as controlling the model complexity.

The source proves the account in two settings. For early stopped least squares on the [[Linear model with additive noise|linear model]] with differently scaled features, in the underparameterized regime $d \ll n$ and with stepsizes $\eta_i \le 1/\sigma_i^2$, the risk as a function of the stopping time is with high probability close to a superposition of U-shaped bias-variance tradeoffs; when their minima fall at different iterations the risk curve can have a double descent shape (Theorem 1). For a [[Two-layer ReLU network (definition)|two-layer ReLU network]] wide enough and initialized at a scale the source bounds, trained by early stopped gradient descent on a quadratic loss, the test error is bounded by such a superposition, governed by the initialization scales and the stepsizes of the two layers (Theorem 2).

For the linear model, epoch-wise double descent is eliminated by choosing the stepsize of each feature as in Proposition 1, so that the individual tradeoffs overlap at the same iteration. For the two-layer network the elimination is not a theorem but a measurement: the source shows that a smaller stepsize for the second layer, or a smaller initialization for the first layer, removes the peak (Section 3.1, Figure 4).

For the convolutional networks the source measures the curve and shows that scaling the stepsizes removes it, without proving that differing layer speeds cause it. On [[CIFAR-10]] with 20% random label noise, decreasing the stepsize of the fully connected layer of a five-layer convolutional network eliminates the peak, and decreasing the stepsizes of the later half of the layers of a ResNet-18 mitigates it; for the ResNet-18 the source states the differing layer speeds as a hypothesis it measures.

The source names the conjecture it argues against: "Nakkiran et al. conjectured that epoch-wise double descent occurs because the training time controls the 'effective model complexity'". Its own finding is that the curve arises for a different reason: "epoch-wise double descent is not a result of controlling the model complexity with early stopping, but a consequence of a superposition of bias variance tradeoffs". It also shows, numerically, that the overall variance as a function of training epochs is increasing and not unimodal, which the account of the epoch-wise curve through the bias-variance decomposition of the model-wise case cannot accommodate (Section 1.2 and Appendix B).

```quote
Nakkiran et al. [] conjectured that epoch-wise double descent occurs because the training time controls the “effective model complexity”. [...] Our main finding is that contrary to model-wise double descent, epoch-wise double descent is not a result of controlling the model complexity with early stopping, but a consequence of a superposition of bias variance tradeoffs.
```

## Proof

The source proves Theorem 1 for early stopped least squares on a Gaussian linear model in Section 2 and Appendix C, by bounding the difference between the risk of the early stopped iterate and the risk of its deterministic proxy; and Theorem 2 for the two-layer ReLU network in Section 3 and Appendix E, by relating the dynamics of gradient descent to those of an associated linear model. The stepsize-scaling result, Proposition 1, is proved in Section 2 and Appendix D.

## Remarks

- The paper does not measure the [[effective model complexity]] of the training procedures it studies; it argues against the effective-model-complexity account of the epoch-wise curve and gives a different mechanism for it.
- The empirical part of the paper follows the setup of [[nakkiran2021deep]] on noisy CIFAR-10, and the source reports that paper's finding that the double descent behaviour it shows on these two networks appears only when they are trained on data with label noise (Section 4); [[nakkiran2021deep]] itself reports model-wise peaks on CIFAR-100 and on IWSLT'14 without label noise.
- The statement is about the epoch-wise curve as a function of training time. It does not speak to the model-wise curve, which the source treats as a separate phenomenon.
- The convolutional networks of Section 4 are not part of the statement's setting: the source states no theorem for them, saying that it has "no theoretical results for those two complicated neural network models" (Section 4), so this note records no architecture.
