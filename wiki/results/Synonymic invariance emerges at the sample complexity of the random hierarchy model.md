---
type: result
summary: A convolutional network trained on a random hierarchy model becomes insensitive to exchanging synonymous input features at the sample complexity, where the rescaled sensitivity curves collapse.
rigor: empirical
provenance: published
source: "[[cagnetta2023how]]"
locator: "Section II.1, Figure 5"
assumes: ["[[Random hierarchy model (definition)]]", "[[Maximal update parametrization of a convolutional network]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
quantity: ["[[Synonymic sensitivity]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Random hierarchy model]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the task be a [[Random hierarchy model (definition)]] with $C$ classes, branching factor $s$, $q$ synonyms per feature and depth $D$, and let a convolutional network of depth $D + 1$ be trained on it as in [[Deep networks learn the random hierarchy model from polynomially many samples]]. The [[Synonymic sensitivity|synonymic sensitivity]] $\varsigma_{2,1}$ of the second layer to exchanges of level-$1$ synonyms has a sigmoidal shape as a function of the number $n$ of training examples, and the curves measured for different vocabulary sizes and depths collapse onto one when $n$ is divided by $C q^D$, where $C q^D$ is the [[Sample complexity of a task|sample complexity]] of the task. The source concludes that the sample complexity is the number of examples at which the hidden representation becomes invariant to exchanging synonyms.

```quote
Notice that all the curves display a sigmoidal shape, signaling the existence of a characteristic sample size which marks the emergence of synonymic sensitivity in the learned representations. Remarkably, by rescaling the $x$-axis by the sample complexity of Eq. (7) (bottom panel), curves corresponding to different parameters collapse. We conclude that the generalization ability of a network relies on the synonymic invariance of its hidden representations.
```

## Method

The networks are the depth-$(D+1)$ convolutional networks of [[Deep networks learn the random hierarchy model from polynomially many samples]], with $s = 2$, $C = q = v$ and varying $D$ and $v$, trained in the maximal update parametrization by SGD on the cross-entropy. The sensitivity $\varsigma_{2,1}$ is measured on a test set of at most $1{,}000$ examples, the smaller of that and the number of data not used for training, as the ratio of Eq. (8) of the source: the mean squared change of the second layer's activations under an exchange of level-$1$ synonyms, over inputs and exchanges, divided by the mean squared change between two unrelated inputs. Each point is averaged over ten instances of the model and of the initialization (Section II.1 and Appendix A.3).

## Remarks

- The second layer is measured because a single linear transformation of the input cannot be invariant to the exchanges in general: the source shows that insensitivity of a linear map would require $v(q-1)$ constraints on $v s$ coefficients, which cannot be met unless $q \le s + 1$ (Section II.1).
- The source also reports the sensitivity of deeper layers and to exchanges of higher-level synonyms, and states that invariance to level-$k$ exchanges is reached from layer $k + 1$ on, with all levels learned at the same sample size (Section II.1 and Figure 6).
- The statement is a measurement: the source reads the collapse of the rescaled curves off Figure 5 and states it as evidence that the sample complexity is the number of examples at which an invariant representation is built.
