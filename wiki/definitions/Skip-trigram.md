---
type: definition
kind: object
summary: A triple of a source token, a destination token and an output token, of the form "A... B C", whose output probability one attention head adjusts.
source: "[[elhage2021mathematical]]"
locator: "Interpretation as Skip-Trigrams"
architectures: ["[[Transformers]]"]
review: draft
---

A **skip-trigram** is a triple of tokens, a source, a destination and an output, written `[source]... [destination][out]`, whose output probability a one-layer attention head adjusts. The head attends from the destination token, the present one, back to the source token and copies information from it, which changes the logit of the output token, the one that follows the destination in the sequence. The ellipsis stands for the positions between the source and the destination, which the head skips.

```quote
Intuitively, this is because each attention head can selectively attend from the present token ("B") to a previous token ("A") and copy information to adjust the probability of possible next tokens ("C"). [...] Together, the three tokens involved form a "skip-trigram" of the form [source]... [destination][out], and the "out" is modified.
```

## Remarks

- The source writes the triple as `[source]... [destination][out]` and as `A… B C`; the ellipsis stands for the positions between the source and the destination, which the head skips.
- A skip-trigram is read off the pair of circuits: the query-key circuit decides which source token a destination attends to, and the output-value circuit decides what the output logit becomes. The same head therefore carries one table of skip-trigrams, and the table can be read from the weights without running the model.
- The source warns that the table is enormous and that a head's entries are not independent: a head that raises both `keep... in mind` and `keep... at bay` must also raise `keep... in bay` and `keep... at mind`, which the source calls a skip-trigram bug.