---
type: result
summary: Every language recognized by a unique or generalized unique hard-attention transformer is recognized by a family of Boolean circuits of constant depth and polynomial size, so it lies in AC0.
rigor: proved
kind: theorem
provenance: published
source: "[[hao2022formal]]"
locator: "Abstract and Theorem 1"
assumes: ["[[Hard attention]]", "[[Constant depth as the input length grows]]", "[[Formal-language recognition task]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Circuit complexity of transformers]]"]
review: draft
---

Let a transformer with [[Hard attention|unique hard attention]] be given: each head attends to a single position, the leftmost one when several positions tie for the largest score. In the source's generalized unique hard attention model the input, attention, activation and output functions are arbitrary, and in its restricted unique hard attention model the activation values are vectors of rational numbers, the attention functions are bilinear, and the feedforward networks use ReLU activations. Let the depth be fixed while the input length grows ([[Constant depth as the input length grows]]), and let the transformer decide membership of words in a formal language ([[Formal-language recognition task]]). Then the language it recognizes is recognized by a family of [[Boolean circuit|Boolean circuits]] of constant depth and polynomial size, and so lies in [[AC0]]. The bound holds for every choice of the weights and for every number of layers and heads of the model.

```quote
We show that UHAT and GUHAT Transformers, viewed as string acceptors, can only recognize formal languages in the complexity class AC0, the class of languages recognizable by families of Boolean circuits of constant depth and polynomial size.
```

## Proof

Theorem 1 of [[hao2022formal]]. Lemma 1 puts any generalized unique hard attention transformer into an informative normal form with the same number of layers and heads, in which every activation value keeps all the values it was computed from. Lemma 2 bounds the number of bits of an activation value at a layer by a function of the number of heads, the layer index, the input length and the alphabet size, which is logarithmic in the input length because the number of layers and heads is fixed. Corollary 1 then gives a depth-three circuit of polynomial size for any function of logarithmically many bits, and Section 7 assembles these circuits for the input function, the attention scores, the comparison of scores, the selection of the attended value and the output function. The restricted unique hard attention model is a subclass of the generalized one, so the same bound applies to it.

## Remarks

- The result is about the encoder portion of the transformer, viewed as a string acceptor over a finite alphabet with an end-of-sequence symbol; it says nothing about a decoder that generates text, and nothing about what training finds.
- The bound is non-uniform: it says that for each input length there is a circuit, not that the circuit can be produced by an algorithm from the length. The source's class [[AC0]] is the non-uniform one.
- The bound subsumes the earlier limitation of [[hahn2020theoretical]]: Hao et al. record that Hahn showed Parity and the Dyck languages are not in GUHAT. It also puts Majority and Equality outside GUHAT, because Parity, Majority and Equality are not in [[AC0]] (Furst et al., recorded in Section 7 of the source), and the Dyck languages are not either (Corollary 3).
- Averaging hard attention is not covered: the source cites prior results that averaging hard attention recognizes Majority (Pérez et al., 2019) and Dyck-1 (Bhattamishra et al., 2020), which are outside [[AC0]] (Section 7 and Corollary 3); over floats the saturated model lies in [[TC0]], while over the rationals it is universal ([[Saturated transformers over the rationals are universal and over floats lie in TC0]]).
- Soft attention is left open by the source, which asks in its conclusion whether soft attention is strictly more powerful than even averaging hard attention.
