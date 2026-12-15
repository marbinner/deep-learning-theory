---
type: result
summary: A convolutional network of depth one more than the hierarchy stays at the error of a random guess on an uncorrelated random hierarchy model even from nine tenths of the data.
rigor: empirical
provenance: published
source: "[[cagnetta2023how]]"
locator: "Section III.4, Figure 9"
assumes: ["[[Uncorrelated random hierarchy model (definition)]]", "[[Maximal update parametrization of a convolutional network]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Random hierarchy model]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the task be an [[Uncorrelated random hierarchy model (definition)]] with $C$ classes, branching factor $s$, $q$ synonyms per feature and depth $D$, so that no patch of the input carries information about the label. A convolutional network of depth $D + 1$, trained on the [[cross-entropy loss]] with [[Stochastic gradient descent (definition)|stochastic gradient descent]], has a test error close to the error of a random guess even when the number $n$ of training examples exceeds nine tenths of the total number $P_{\max}$ of data, for $q = C = v$, particularly for $v > 2$.

> [!notation]
> - $P_{\max}$ — the total number of distinct data that the rules of a random hierarchy model generate.

```quote
To support the argument that learning is possible because of the detection of local input-label correlations, we show that their removal in the RHM leads to a sample complexity exponential in $d$, even for deep networks. [...] Indeed, deep CNNs with depth $L+1$, trained on this uncorrelated RHM, are cursed by dimensionality, as shown in Fig. 9. The CNN test error is close to $\epsilon_{\text{rand}}$, given by randomly guessing the label, even for $P/P_{\text{max}}>0.9$, particularly for $v>2$.
```

## Method

The networks are the depth-$(D+1)$ convolutional networks of [[Deep networks learn the random hierarchy model from polynomially many samples]], with filter size $s$, non-overlapping patches, ReLU activations, a width between four and eight times $v^s$, and training in the maximal update parametrization by SGD on the cross-entropy. The instances have $s = 2$, $q = C = v$ and $D = 2$ or $D = 3$; the test error is plotted against $n/P_{\max}$ for several vocabulary sizes, and the dashed line of each panel is the error of a uniform random guess (Section III.4 and Appendix A).

## Remarks

- The source writes `P` for the number of training examples and `P_{max}` for the total number of data; this note writes $n$ and $P_{\max}$.
- The uncorrelated model is the control for the correlated one: the two differ only in whether the label depends on the local patches, so a comparison of the two measures what the correlations are worth ([[Deep networks learn the random hierarchy model from polynomially many samples]]).
