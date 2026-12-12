---
type: result
summary: Under the assumption that every contextual embedding is unique, a contextual representation of a sentence carries exactly as much information about a word-level property as the sentence itself.
rigor: proved
kind: theorem
provenance: published
source: "[[pimentel2020information]]"
locator: "Theorem 1"
assumes: ["[[Unique contextual embeddings]]"]
about: ["[[Probing]]", "[[Linear probes]]"]
review: draft
---

Let the representation $Z$ of a token be the output of a contextualized embedder on its sentence $S$, and let $T$ be a word-level property of the token, such as its part of speech. Under [[Unique contextual embeddings]] the embedder is a bijection between sentences and sequences of embeddings, and it has an inverse. Then the representation carries no more information about the property than the sentence itself:

$$\mathrm{I}(T;S)=\mathrm{I}(T;Z),$$

where $\mathrm{I}$ is the [[Mutual information of a representation with a property|mutual information]].

```quote
It directly follows from Assumption 1 that bert is a bijection between sentences $\mathbf{s}$ and sequences of embeddings $\langle\mathbf{r}_{1},\ldots,\mathbf{r}_{|\mathbf{s}|}\rangle$. [...] $\textsc{bert}(S)$ cannot provide more information about $T$ than the sentence $S$ itself.
```

## Proof

In the source, by the data-processing inequality twice (Section 4.1): the representation carries no more information about the property than the sentence, and the inverse map from the representation back to the sentence carries no more than the representation, so the two are equal. The inequality is tight because the data-processing inequality is tight for a bijection.

## Remarks

The source writes the embedder as `bert`; the statement here writes the representation as $Z$, with $S$ the sentence it comes from. The theorem is not about BERT in particular: the paper notes, in footnote 5 to its proof, that the result rests on the data-processing inequality being tight for bijections. The proof itself uses the assumption only through that bijection, so on this wiki's reading the theorem holds for any contextualized embedder that is one-to-one on sentences and positions, as the assumption states; the paper does not state this extension.

The result bounds what a probe can read: no probe of the representation can extract more about the property than a probe of the sentence itself. It does not say that the representation is hard to probe, nor that the property is easy to extract from it; the paper says that for perfect probes the result holds, that in practice the maps it uses may be hard to approximate, and that future work should operationalize ease of extraction, which it leaves open (Sections 4.2–4.3).

The theorem is a mathematical identity about mutual information, not an empirical result: the proof mentions no architecture, initialization, objective, algorithm or regime, and the statement holds for every contextualized embedder that is one-to-one on sentences. The theorem's own terms fix only the target $T$ and the embedder, both named in [[Unique contextual embeddings]]; the paper says nothing about the other parts of the setup either way.

The statement is about a word-level property, as in the source, where the embedder maps each token to a vector given its whole sentence. A sentence-level property is read from the same representation, and the equality extends to it under the same assumption, since the representation determines the sentence.
