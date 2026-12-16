---
type: result
summary: "With two linear layers per block and a penalty on the non-last layers vanishing with depth, all global optima of cross-entropy or mean squared error loss are approximately collapsed as depth grows."
rigor: proved
kind: corollary
provenance: published
source: "[[sukenik2025neural]]"
locator: "Corollary 4.7"
assumes: ["[[One-hot class labels]]", "[[Balanced class sizes]]", "[[Unique samples and context-determined labels]]", "[[Deep post-LayerNorm ResNets and transformers with two linear layers per block]]", "[[Cross-entropy or mean squared error loss]]", "[[Depth-dependent weight decay with a constant penalty on the last layer]]", "[[Positive optimal loss of the generalized unconstrained features model]]", "[[Exact minimizer of the training objective]]", "[[Depth of the architecture tends to infinity]]"]
independent-of: [initialization]
shows: ["[[Neural collapse]]"]
uses: ["[[The four properties of neural collapse]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Consider the post-LayerNorm residual networks $L$-RN2 and transformers $L$-T12 or $L$-T22 (the source's `L-Tx2` architectures for x equal to one or two) with ReLU activation and $L$ blocks, with balanced class sizes, [[One-hot class labels|one-hot class labels]], and training data satisfying [[Unique samples and context-determined labels|uniqueness for ResNets or context-determined labels for transformers]]. The training objective is the [[Cross-entropy or mean squared error loss|cross-entropy or mean squared error]] loss plus [[Depth-dependent weight decay with a constant penalty on the last layer|a constant penalty on the last-layer weight matrix and a penalty vanishing faster than $1/\log L$ on the other penalized parameters]]. Assume also that the associated generalized unconstrained features model has [[Positive optimal loss of the generalized unconstrained features model|positive optimal loss]]. Every global minimizer of that objective, for which the parameters are an [[Exact minimizer of the training objective|exact minimizer]], exhibits approximate [[Neural collapse|neural collapse]], and the approximation becomes tighter as the depth $L$ increases: for every tolerance, all global optima lie within that tolerance of a perfectly collapsed configuration once $L$ is large enough.

```quote
#### Corollary 4.7 .

Let the architecture be $L$-RN2 or $L$-Tx2 for x $\in\{1,2\}$. Assume the training data $(X,Y)$ satisfies Assumption 4.4 and the assumptions of Theorem 4.6. Using CE or MSE loss, all global optima of the optimization problem (11) exhibit approximate neural collapse which gets tighter as $L$ increases.
```


## Remarks

- The source states the corollary for the metrics of its Definition 3.4: NC1, NC2A or NC2B, and NC3.
- The vanishing-regularization requirement is necessary for this construction; the source notes that the result cannot hold with only a constant penalty on the last layer and a non-vanishing penalty on the other layers, and that for two linear layers per block and constant regularization the behavior of global optima remains open.
- The result is about global optima, not about the iterates of gradient descent.
- The theoretical residual networks are again the dense $L$-RN2 architectures of Definition 3.1, which are also the ResNets of the experiments.
