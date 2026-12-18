---
type: result
summary: A convolutional network of depth one more than the hierarchy learns a random hierarchy model from a number of examples that grows as a power of the input dimension.
rigor: empirical
provenance: published
source: "[[cagnetta2023how]]"
locator: "Section II, Eq. (7), Figures 3 and 4"
assumes: ["[[Random hierarchy model (definition)]]", "[[Maximal update parametrization of a convolutional network]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
quantity: ["[[Sample complexity of a task]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Random hierarchy model]]", "[[Feature learning in deep non-linear networks]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the task be a [[Random hierarchy model (definition)]] with $C$ classes, branching factor $s$, $q$ synonyms per feature and depth $D$, and let the $n$ training inputs be drawn uniformly at random without replacement from the data that its rules generate. A convolutional network of depth $D + 1$ whose filters have the size $s$ of an input patch, trained on the [[cross-entropy loss]] with [[Stochastic gradient descent (definition)|stochastic gradient descent]], has a [[Sample complexity of a task|sample complexity]]

$$n^\star \simeq C\,q^{D}, \qquad \text{that is} \qquad \frac{n^\star}{C} \simeq d^{\,\log q / \log s},$$

where $d = s^D$ is the input dimension. The sample complexity is therefore a power of the input dimension and does not depend on the vocabulary size $v$, so the number of examples needed grows polynomially rather than exponentially in $d$.

```quote
For networks having a depth larger than that of the RHM $L$, the test error displays a sigmoidal behavior as a function of the training set size. [...] The bottom panels of Fig. 3 and Fig. 4 (and Fig. 12, Fig. 13) show that

$$P^{*}\simeq n_{c}m^{L}\Leftrightarrow\frac{P^{*}}{n_{c}}\simeq d^{\,\ln(m)/\ln(s)},$$

(7)

independently of the vocabulary size $v$. Since $P^{*}$ is a power of the input dimension $d\,{=}\,s^{L}$, the curse of dimensionality is beaten, which evidences the ability of deep networks to harness the hierarchical compositionality of the task.
```

## Method

The networks have $D + 1$ layers, filter size $s$ and non-overlapping patches, so that each filter reads a group of $s$ features that one higher-level feature generated; the spatial dimension of the representation falls by a factor $s$ at every layer. They have ReLU activations, a width $H$ between four and eight times $v^s$, and are trained in the maximal update parametrization, with SGD on the cross-entropy, batch size $128$ for $n \ge 128$ and $n$ otherwise, a learning rate that cosine-anneals from $10^{-1}$ to $10^{-2}$ over $100$ epochs, and training that stops when the loss reaches $10^{-3}$. The measurements of Figures 3 and 4 vary the vocabulary size $v$ and the depth $D$, with $s = 2$, at $C = v$ and $q = v$ (Figure 3) and at $C = v$ and $q \le v$ (Figure 4), so the number of classes equals the vocabulary size and the number of synonyms never exceeds $v$; Figure 12 varies $C$ at $v = 256$ and $q = 23$, and Figure 13 is for fully connected networks; each point is averaged over ten instances of the model and of the initialization (Section II and Appendix A).

## Remarks

- The source writes `P^*` for the sample complexity, `n_c` for the number of classes, `m` for the number of synonyms and `L` for the depth; this note writes $n^\star$, $C$, $q$ and $D$.
- The statement is a measurement: the source defines the sample complexity as the smallest $n$ at which the test error is below one tenth of the error of a random guess, and reads it off the measured curves of Figures 3 and 4.
- The source reports that the ability to learn the task depends on the training regime, and states that the same architectures trained in the lazy regime are cursed by dimensionality (Section II, and Figure 14 in Appendix F). That finding is not part of this statement, whose condition is the maximal update parametrization.
- The result is for the architecture named: a two-layer fully connected network is cursed in the same model ([[Two-layer networks are cursed on the random hierarchy model]]), and a fully connected network deeper than the hierarchy needs a larger number of examples ([[Fully connected networks need a larger sample complexity than tailored convolutional ones]]).
- On [[Feature learning in deep non-linear networks]]: The open problem asks whether the feature-learning mechanism can be characterized beyond two-layer networks on synthetic targets; this measurement shows that a convolutional network of depth $D + 1$ trained in the maximal update parametrization learns the random hierarchy model from a number of examples $n^\star$ that is a power of the input dimension $d$; the source reports that the same architectures trained in the lazy regime, for the maximal case, and two-layer fully connected networks are cursed by dimensionality (Section II, Figures 2, 3, 4 and 14).
