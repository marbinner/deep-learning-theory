---
type: result
summary: A fully connected network deeper than the hierarchy learns a random hierarchy model, but its sample complexity carries an extra factor that is polynomial in the input dimension compared with a tailored convolutional network.
rigor: empirical
provenance: published
source: "[[cagnetta2023how]]"
locator: "Appendix F, Figure 13"
assumes: ["[[Random hierarchy model (definition)]]", "[[Maximal update parametrization (definition)]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Random hierarchy model]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the task be a [[Random hierarchy model (definition)]] with $C = q = v$ classes and synonyms, branching factor $s = 2$ and depth $D$, and let a fully connected network of depth larger than $D + 1$ be trained on it on the [[cross-entropy loss]] with [[Stochastic gradient descent (definition)|stochastic gradient descent]]. The network learns the task, and its [[Sample complexity of a task|sample complexity]] is larger than that of a convolutional network of depth $D + 1$ tailored to the structure of the task by an additional factor that is a power of the input dimension and does not depend on the vocabulary size, on the number of classes or on the number of synonyms. The source reports the factor as `2^L` in the text of Appendix F and as `s^L` in the caption of Figure 13; the measurements have $s = 2$, where the two agree.

```quote
Fig. 13shows the behavior of the sample complexity for deep fully-connected networks having depth larger than $L+1$, which are not tailored to the structure of the RHM. Notice that changing architecture seems to induce an additional factor of $2^{L}$ to the sample complexity, independent of $v$, $n_{c}$ and $m$. This factor is also polynomial in the input dimension.
```

## Method

The measurement is on instances with $s = 2$ and $C = q = v$, so that the number of classes, the number of synonyms and the vocabulary size are equal, and with varying depth $D$ and vocabulary size $v$. The networks are fully connected with depth $D$ (solid lines) or with depth $6 > D$ (dashed lines), ReLU activations, a width chosen as in the other experiments of the source, and training in the maximal update parametrization by SGD on the cross-entropy. The sample complexity is read off the test error against the number of training examples, and the factor is read off the ratio of the measured sample complexity to the law of the convolutional networks (Appendix F, Figure 13).

## Remarks

- The source writes `2^L` in the text and `s^L` in the caption of Figure 13; the two agree in the measurement, which has $s = 2$.
- The source says that the factor "seems to induce" the change, which is an observation on the measured curves and not a derivation.
- The comparison is with [[Deep networks learn the random hierarchy model from polynomially many samples]], whose networks have filters of the size of an input patch and depth one more than the hierarchy.
