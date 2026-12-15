---
type: result
summary: A two-layer fully connected network learns a random hierarchy model only from a number of examples proportional to the total number of data, which is exponential in the input dimension.
rigor: empirical
provenance: published
source: "[[cagnetta2023how]]"
locator: "Section II, Eq. (6) and Figure 2"
assumes: ["[[Random hierarchy model (definition)]]", "[[Maximal update parametrization (definition)]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Random hierarchy model]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the task be a [[Random hierarchy model (definition)]] with $C$ classes, branching factor $s$, $q$ synonyms per feature and depth $D$, and let the $n$ training inputs be drawn uniformly at random without replacement from the data that its rules generate. In the maximal case of the parameters, in which the vocabulary size is $v = C$ and the number of synonyms is $q = v^{s-1}$ so that every sequence of $d$ features is available, a two-layer fully connected network trained on the [[cross-entropy loss]] with [[Stochastic gradient descent (definition)|stochastic gradient descent]] learns the task only when $n$ is a significant fraction of the total number of data

$$P_{\max} = C\, q^{(d-1)/(s-1)} = v^{d},$$

where $d = s^D$ is the input dimension. The number of examples at which the test error has fallen to $0.7$ times the error of a random guess grows in proportion to $P_{\max}$, so it grows exponentially in the input dimension.

> [!notation]
> - $P_{\max}$ — the total number of distinct data that the rules of a random hierarchy model generate.

```quote
Let us begin with the sample complexity of two-layer fully-connected networks. As shown in Fig. 2, in the maximal case $n_{c}\,{=}\,v$, $m\,{=}\,v^{s-1}$ these networks learn the task only if trained on a significant fraction of the total number of data $P_{\text{max}}$. [...] The bottom panel of Fig. 2, in particular, highlights that the number of training data required for having a test error $\epsilon\,{\leq}\,0.7\,\epsilon_{\text{rand}}$, with $\epsilon_{\text{rand}}\,{=}\,1-n_{c}^{-1}$ denoting the error of a random guess of the label, is proportional to $P_{\text{max}}$.
```

## Method

The measurement is made on instances with $D = s = 2$, so that the input has $d = 4$ features, and with $v = C = q$, which is the maximal case: every sequence of four features is available. The inputs are a one-hot encoding of the features of $\mathcal{A}_1$, whitened over the channels, and the training points are distinct, sampled without replacement from the $P_{\max}$ available data. The networks are fully connected with one hidden layer, ReLU activations, and a width $H$ chosen between four and eight times $v^s$, large enough that the training loss reaches zero and that a larger width does not improve the test accuracy. They are trained in the maximal update parametrization by SGD on the cross-entropy, with batch size $128$ for $n \ge 128$ and $n$ otherwise, a learning rate that cosine-anneals from $10^{-1}$ to $10^{-2}$ over $100$ epochs, and training stops when the loss reaches $10^{-3}$. The test set has $\min(P_{\max} - n,\, 20{,}000)$ points, and each point is averaged over ten instances of the model and of the initialization (Section II and Appendix A).

## Remarks

- The source writes `P` for the number of training examples, `P_{max}` for the total number of data, `n_c` for the number of classes and `m` for the number of synonyms; this note writes $n$, $P_{\max}$, $C$ and $q$.
- The source states that it uses the maximal update parametrization, "equivalent to having the standard $H^{-1/2}$ scaling of the hidden layer weights plus an extra factor of $H^{-1/2}$ at the last layer", and writes the width as `H` (Section II).
- The result is a measurement on instances of one size and of the maximal case only; the source states the proportionality to $P_{\max}$ from the measurements of Figure 2, not as a theorem.
