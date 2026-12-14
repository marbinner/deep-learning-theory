---
type: definition
kind: quantity
summary: The probability that the factoid of a generated document is not a fact.
source: "[[kalai2024calibrated]]"
locator: "Corollary 1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

For the generated fact distribution $q$ of [[Semantic calibration of a language model]] and the set $G$ of [[Hallucination|hallucinations]], the **hallucination rate** is

$$q(G) = \sum_{z \in G} q(z) ,$$

the probability that the factoid of a generated document is not a fact.

```quote
where $D_{LM}=A({\bf x}_{\mathrm{train}})$, $g(H)$ is the LM hallucination rate, and $\widehat{MF}$ is defined in Eq. 5.
```

## Remarks

- The rate is of the pieces of information that generated documents carry, and not of tokens or of documents. A document can be false in its details and still carry a fact, and the source's model allows one factoid per document.
- The rate is over the documents the model generates without a prompt under the model of [[Unconditional generation]], and the source studies how prompts change it in its Appendix B.1.
