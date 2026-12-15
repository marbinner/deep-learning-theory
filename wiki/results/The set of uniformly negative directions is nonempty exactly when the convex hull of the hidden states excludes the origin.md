---
type: result
summary: A uniformly negative direction of a set of hidden states exists exactly when their convex hull does not contain the origin, and with layer normalization the hidden states of a trained model miss the origin almost surely.
rigor: proved
kind: theorem
provenance: published
source: "[[gao2019representation]]"
locator: "Theorem 2 and Appendix C"
assumes: ["[[Input embedding tied to the output classifier]]", "[[One word's embedding is optimized with every other parameter fixed]]"]
independent-of: [data, target, initialization, algorithm, regime]
shows: ["[[Anisotropy of embeddings]]"]
architectures: ["[[Transformers]]"]
review: draft
---

A [[A uniformly negative direction of the hidden states|uniformly negative direction]] of a set of hidden states (none of them zero) exists if and only if the convex hull of the hidden states does not contain the origin. The condition is therefore geometric: the log-likelihood pulls the embedding of a word that does not occur without bound exactly when the convex hull of the hidden states of the corpus excludes the origin (its extreme case is [[The row of a word that does not occur in a tied model diverges]]). The paper argues in its Appendix C that this happens in practice for models with layer normalization: under mild conditions on the learned scale and bias of the normalization, the affine image of the normalized hidden states misses the origin almost surely, so the condition is met by trained models with layer normalization rather than being a degenerate one.

```quote
There exists a $v$ that is a uniformly negative direction of a set of hidden states, if and only if the convex hull of the hidden states does not contain the origin.
```

## Method

The source proves the equivalence in its appendix: a hyperplane strictly separating the origin from the convex hull gives, by the separating hyperplane theorem, a direction on which every hidden state scores negatively, and conversely a uniformly negative direction puts every hidden state in the open half-space that direction defines, which the origin is not in. The almost-sure claim of Appendix C normalizes each hidden state to zero mean and unit variance and rescales and translates it by learned parameters, and argues under mild conditions on those parameters that the resulting affine image of the unit sphere does not contain the origin.

## Remarks

- The theorem is a criterion for the existence of a uniformly negative direction, not a measurement that trained models meet it: the almost-sure claim of Appendix C is argued under mild conditions on the learned scale and bias and verified empirically on the models of the paper, not proved for trained models.
- Layer normalization does not remove the effect; the paper's Appendix C makes the opposite claim, that the normalization is what puts the hidden states off the origin almost surely.
- The theorem is about the hidden states of one corpus at one layer; it says nothing about how those hidden states were produced, which is why the condition lists only the tying and the one-embedding-fixed assumptions, and the equivalence holds whatever architecture produced the hidden states.
- The source quotes the direction as `v` and the hidden states as `h_i`; this note states the criterion in words, so it declares no letter for them.