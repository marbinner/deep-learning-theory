---
type: result
summary: There is a transformer of depth twice the depth of a threshold circuit that, given the serialized circuit and an input string, returns the value the circuit computes.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2023parallelism]]"
locator: "Lemma 3 and Theorem 3"
assumes: ["[[Saturated transformer (definition)]]", "[[Constant depth as the input length grows]]"]
independent-of: [data, target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Circuit complexity of transformers]]"]
review: draft
---

Let a threshold circuit be given, serialized in prefix form, and let a bitstring be given as its input. Then there is a transformer of depth twice the depth of the circuit, with [[Saturated transformer (definition)|saturated attention]], fractional positional embeddings and thresholded linear pooling functions, that takes the serialized circuit together with the bitstring and returns the value that the circuit computes on that input. The circuit value problem for the threshold circuits of [[TC0]] is therefore solved by a transformer whose depth is twice the depth of the circuit, and the transformer is given the circuit as part of its input.

```quote
Theorem 3 . Depth-$2d$ transformers can solve CVP for depth-$d$ $\mathsf{TC}^{0}$ circuits.
```

## Proof

Lemma 3 and Theorem 3 of [[merrill2023parallelism]]. The construction uses two transformer layers for each level of the circuit. The first attention layer lets each argument token find the gate it belongs to and retrieve the value of the node it points to, and the second lets each gate collect the values of its arguments and compare their count with the gate's threshold. The input is the serialization of the circuit followed by the bits of its input, and fractional positional embeddings let a position compare itself with the positions of the circuit's nodes. Two layers per level give a transformer of depth twice the depth of the circuit, which evaluates the output node.

## Remarks

- The transformer is given the circuit as part of its input, so this is a lower bound for instruction following, not a proof that a transformer recognizes every language in [[TC0]] on its own. The source asks whether the upper bound of [[Log-precision transformers recognize only languages in uniform TC0]] is tight and says that it does not answer the question there (Section 7).
- The construction uses saturated attention, fractional positional embeddings and thresholded linear pooling functions, and its weights are constructed rather than learned. The source does not claim that training finds such a transformer.
- The result is about a circuit whose depth is fixed while its size grows; the transformer's depth is twice that fixed depth, so the construction stays within a constant depth as the input length grows.
