---
type: result
summary: "On CoFe, replacing target-side words with random fictional characters causes huge drops in exact-match and structural accuracy, so in-context compositional generalization is much weaker on unfamiliar words than on commonly used ones."
rigor: empirical
provenance: published
source: "[[an2023examples]]"
locator: "Section 5, Figure 9; Appendix C.7"
about: ["[[Compositional generalization]]", "[[Learning a rare pattern or its examples]]", "[[Combining rules in context]]"]
assumes: ["[[Tasks with input-output demonstrations]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Compositional generalization (definition)]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the in-context semantic-parsing suite CoFe built from COGS by [[an2023examples]], replacing each target-side word with a fictional word made of random characters of the same length, drawn from the alphabet — words that large language models hardly encounter during pretraining — causes huge drops in exact-match accuracy and also lowers structural accuracy, the accuracy of the structural sketch that keeps only structural terminals such as parentheses and commas (Section 5, Figure 9; Appendix C.7); the variant runs under the atom-closer prompt order rather than the structure-closer order the paper uses by default (Appendix C.7). The source reads this as a failure of in-context compositional generalization to recombine fictional words as well as commonly used ones, and says that the prediction of the structural sketch is not decoupled from word-level patterns.

```quote
The term “fictional words” means that these words are made up by us, so that large language models hardly encounter them during pre-training. [...] The ideal compositional generalization requires that the recombination of primitives should be independent of the surface form in primitives. [...] To test whether in-context learning could use fictional words, we replace each target-side word with random characters (e.g., replace “CAT” with “MXR”, detailed in Appendix C.7). Figure 9 shows the huge drops after changing words. Moreover, we investigate the structural accuracy by only keeping the structural terminals (e.g., parentheses and commas) in predictions. Figure 9 shows that the structural accuracy is also affected by fictional words. It indicates that on performing in-context compositional generalization, the prediction of structural sketch is not decoupled with word-level patterns.
```

## Method

Empirical. [[an2023examples]] evaluate six GPT-series models in context on CoFe, which converts the COGS semantic-parsing benchmark into in-context tasks with held-out combinations of primitives. In the fictional-word variant, every target-side word is replaced by a word of the same length made of random characters drawn from the alphabet (Appendix C.7); the source states that the atom-closer prompt order is used for this variant because it performs better than the default structure-closer order. Exact-match accuracy and structural accuracy are compared in Figure 9 with and without the replacement. The method is read from Sections 2 and 5, Appendix C.7 and the source's paper note.

## Remarks

- The comparison isolates familiarity of the surface tokens: the grammar and the in-context demonstrations are those of CoFe, and the output words are replaced by strings of the same lengths that the models have hardly seen in pretraining. The result does not vary the number of distinct examples or the number of repetitions of a pattern; it shows that replacing familiar tokens with unfamiliar ones lowers in-context compositional accuracy.
- The paper reports the drops in Figure 9 and in its appendix rather than as numbers in the running text; the statement here is limited to the direction and scope the source states.
- The result is about in-context learning in pretrained models, not about training a model from scratch on a fixed number of examples of a rare pattern. The source does not report the pretraining objective or the algorithm that produced the pretrained GPT-series models, so those parts of the setup are listed as unreported. The source's own contrast is between fictional words and commonly used words inside one in-context setting; the comparison with learning a rare pattern from a fixed number of its examples — the question of [[Learning a rare pattern or its examples]] — is this wiki's framing, and the source does not state it.
- On [[Combining rules in context]]: the source states that replacing each target-side word with random characters causes huge drops in both exact-match accuracy and structural accuracy, so the prediction of the structural sketch is not decoupled from word-level patterns; the source frames this as one of the two challenges that remain for in-context compositional generalization, alongside the requirement that the in-context examples cover the linguistic structures of the test case.
