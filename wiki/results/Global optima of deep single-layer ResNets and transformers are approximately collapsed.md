---
type: result
summary: "For deep post-LayerNorm ResNets and transformers with one linear layer per block and constant weight decay, all global optima of the cross-entropy or mean squared error loss are approximately collapsed as depth grows."
rigor: proved
kind: corollary
provenance: published
source: "[[sukenik2025neural]]"
locator: "Corollary 4.5"
assumes: ["[[One-hot class labels]]", "[[Balanced class sizes]]", "[[Unique samples and context-determined labels]]", "[[Deep post-LayerNorm ResNets and transformers with one linear layer per block]]", "[[Constant weight decay excluding biases and embeddings]]", "[[Cross-entropy or mean squared error loss]]", "[[Positive optimal loss of the generalized unconstrained features model]]", "[[Exact minimizer of the training objective]]", "[[Depth of the architecture tends to infinity]]"]
independent-of: [initialization]
shows: ["[[Neural collapse]]"]
uses: ["[[The four properties of neural collapse]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Consider the post-LayerNorm residual networks $L$-RN1 and transformers $L$-T11 or $L$-T21 with ReLU activation and $L$ blocks, with balanced class sizes, [[One-hot class labels|one-hot class labels]], and training data satisfying [[Unique samples and context-determined labels|uniqueness for ResNets or context-determined labels for transformers]]. The training objective is the [[Cross-entropy or mean squared error loss|cross-entropy or mean squared error]] loss plus [[Constant weight decay excluding biases and embeddings|constant weight decay excluding biases and embedding parameters]]. Assume also that the associated generalized unconstrained features model has [[Positive optimal loss of the generalized unconstrained features model|positive optimal loss]]. Every global minimizer of that objective, for which the parameters are an [[Exact minimizer of the training objective|exact minimizer]], exhibits approximate [[Neural collapse|neural collapse]], and the approximation becomes tighter as the depth $L$ increases: for every tolerance, all global optima lie within that tolerance of a perfectly collapsed configuration once $L$ is large enough.

```quote
#### Corollary 4.5 .

Let the architecture be $L$-RN1 or $L$-Tx1 for x $\in\{1,2\}$. Assume the training data $(X,Y)$ satisfies Assumption 4.4 and all the assumptions of Theorem 4.3. Using CE or MSE loss, all global optima of the optimization problem (7) exhibit approximate neural collapse which gets tighter as $L$ increases.
```


## Remarks

- The source states the corollary for the metrics of its Definition 3.4: NC1, NC2A or NC2B, and NC3. The statement above says approximate neural collapse in the sense of that definition.
- The result is about global optima, not about the iterates of gradient descent; the source's experiments train with gradient descent at finite depths as separate evidence.
- The source's residual networks are the $L$-RN1 architectures with dense linear layers and LayerNorm of Definition 3.1; its experiments train ResNets and transformers. The statement holds for the architectures of Definition 3.1 and Definition 3.2, including pre-norm variants by Appendix B of the source.
- The result does not require uniqueness of the minimizer; every global minimizer is approximately collapsed.
