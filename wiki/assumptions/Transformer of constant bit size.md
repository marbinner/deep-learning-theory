---
type: assumption
summary: Every parameter of the transformer is represented in a fixed number of bits, so the bit-size of the model — the precision times the number of parameters — does not grow with the input length.
axis: architecture
source: "[[liwang2025constantbitsize]]"
locator: "Section 2.3; Remark 5"
architectures: ["[[Transformers]]"]
review: draft
---

A transformer of **constant bit size** represents each parameter in a fixed number of bits, and the source defines its bit-size as the precision times the number of parameters, the total number of bits of the model. The construction of [[liwang2025constantbitsize]] keeps the parameter count and the precision constant as the input length grows; its bit-size counts only the bits of the parameters.

```quote
A transformer is said to be of $p$-bit precision if each parameter is represented using $p$ bits. We define the bit-size of a transformer $\mathsf{TF}_{\theta}$ as $p\times|\theta|$, meaning that the entire model can be represented by using $p\times|\theta|$ bits. [...] the input to $\mathsf{hardmax}$ is always one-hot, so is the resulted attention distribution.
```

## Remarks

- The condition is on the architecture: it fixes how many bits the parameters carry, and says nothing about the data, the task or how the parameters are found.
- The source's comparison with earlier Turing-completeness proofs (Remark 5) is in terms of the bits the model carries: the earlier proofs need either precision that grows with the number of tied maxima — hardmax outputs fractions such as $1/t$ — or an embedding dimension that grows with the encoded circuit, and the one-hot attention of the Post-machine simulation avoids both. The source does not order its condition against the log-precision setting of [[Bounded-precision state]]; its Table 1 lists the precision of the prior constructions as `O(log t(n))` bits and its own as constant. The two conditions are not comparable as stated: one bounds the bits of the parameters, the other the bits of the values during the computation.
- The construction uses hardmax attention, which the source adopts as a realistic abstraction of softmax (Section 2.3) and offers a right-most variant of (Remark 5); the source says nothing about softmax attention.
