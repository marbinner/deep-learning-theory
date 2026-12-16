---
type: assumption
summary: The network is a small multilayer perceptron with two hidden layers of size 3.
axis: architecture
source: "[[meloux2025everything]]"
locator: "Section 3, and Figure 2 caption"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The network is a small [[Multilayer perceptron|multilayer perceptron]] with two hidden layers of size 3, used by the source's XOR example. The activation functions and the output layer are those of the small XOR model of the source (Figure 2 describes it as two hidden layers of size 3; Section 3 states that it has a single logit output).

```quote
We train a small MLP with two hidden layers of size 3 to compute the XOR function perfectly.
```

## Remarks

This is the architecture of the single XOR experiment of Section 3. The quantitative experiments of Section 4 use a family of networks with layer sizes $(2,k,k,n)$ that includes this one at $k = 3$ and one target gate; they are covered by [[Multilayer perceptron for Boolean gates]].
