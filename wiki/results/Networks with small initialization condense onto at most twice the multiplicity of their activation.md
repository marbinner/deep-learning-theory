---
type: result
summary: Across the networks of its experiments, the source finds that the maximal number of condensed orientations in the initial training is twice the multiplicity of the activation function.
rigor: empirical
provenance: published
source: "[[zhou2021condensation]]"
locator: "Sections 4, 6; Appendix A.7"
assumes: ["[[Small initialization of the weights]]"]
unreported: ["data", "target", "objective", "regime"]
shows: ["[[Condensation of hidden weights]]"]
uses: ["[[Multiplicity of an activation function]]", "[[Condensation of hidden weights]]"]
models: []
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
supports: ["[[Maximal number of condensed orientations is twice the multiplicity of the activation]]"]
review: draft
---

When a fully connected network is trained with a small initialization, the input weights of its hidden units align to a few isolated orientations rather than staying spread out: this is [[Condensation of hidden weights]]. Across the networks and activation functions of the source's experiments, the maximal number of condensed orientations in the initial training stage is **twice the [[Multiplicity of an activation function|multiplicity]]** of the activation function. The source reports that, for a multiplicity-one activation ($\tanh$, the logistic function, softplus), the hidden weights condense at two opposite directions, that is one line; for $x\tanh(x)$ (multiplicity two) at two lines; and for $x^2\tanh(x)$ (multiplicity three) at three lines. The training data change how many of these orientations are reached, but not the maximum.

```quote
Our extensive experiments suggest that the maximal number of condensed orientations in the initial training is twice the multiplicity of the activation function used in general NNs.
```

## Method

The source trains fully connected networks of size $d$-$m$-$\cdots$-$m$-$d_{\mathrm{out}}$ with all parameters initialized from a Gaussian of mean zero and a small variance, by Adam with full batch (synthetic data) or batch size $128$ (CIFAR-10), on the mean squared error or cross-entropy loss. The experiments cover three settings. The CIFAR-10 experiment uses a ResNet-18-like network whose convolution part is kept, with ReLU activation and Glorot initialization, and whose fully connected layers have size $1024$-$1024$-$10$ and are initialized from a Gaussian of variance $1/m_{\rm out}^3$; the fully connected activation is $\tanh$, sigmoid, softplus or $x\tanh(x)$ in the four sub-figures (Figure 2). The synthetic experiments use two-layer networks of size $5$-$50$-$1$ with $n=80$ samples in dimension $d=5$ (Figure 3) and six-layer networks with residual connections, $d=3$, $m=18$ and $n=80$ (Figure 4). For each activation it measures the cosine similarity between the input weights of pairs of hidden neurons and reads off how many blocks of near-unit similarity appear. The one-dimensional synthetic experiment (Figure 6) draws the direction field of the weights with the residual against the target function, and counts its stable lines directly. The counts are read in the initial stage, the period over which the leading-order Taylor expansion stays valid, taken in the experiments as before the loss decays to $70\%$ of its initial value.

## Remarks

- This is the **empirical** statement of the source, which states the general case as a conjecture: "Through these experiments, we conjecture that the maximal number of condensed orientations at initial training is twice the multiplicity of the activation function used" (Section 4.3). The source proves the bound only for a multiplicity-one activation with arbitrary-dimensional input and for a one-dimensional input with arbitrary multiplicity ([[A layer condenses onto at most twice the multiplicity of its activation]]). The general case is [[Maximal number of condensed orientations is twice the multiplicity of the activation]].
- The source reports that the data affect how many condensed orientations appear but not the maximum: simple data, such as low-frequency targets, can lead to fewer orientations (Appendix A.7).
- The number of condensed orientations is read off from the cosine similarity of the weights, a measure of alignment, not from a proof that the weights converge.
- The "one line" for a multiplicity-one activation counts two opposite directions as one line, the source's own convention; the one-dimensional direction-field experiment (Figure 6) counts the stable lines of the field, one for $\tanh$, two for $x\tanh(x)$ and three for $x^2\tanh(x)$.
- The experiments cover fully connected and convolutional networks in several depths (two-layer, six-layer residual, and the fully connected layers of a ResNet-18-like network); no single model note covers all of them, so the setting is named in the Method section above.