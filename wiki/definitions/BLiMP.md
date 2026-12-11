---
type: definition
kind: object
family: benchmark
aliases: [Benchmark of Linguistic Minimal Pairs]
summary: "A challenge set of 67 minimal-pair paradigms, 1,000 sentence pairs each, that measures whether a language model is sensitive to grammatical acceptability contrasts across phenomena of English syntax, morphology and semantics."
source: "[[warstadt2020blimp]]"
locator: "Abstract; Sections 1 and 3; Table 1"
measures: "Whether a language model is sensitive to contrasts in grammatical acceptability across a wide range of phenomena of English syntax, morphology and semantics; because the pairs differ minimally, a preference for the acceptable sentence is indirect evidence of the model's linguistic knowledge of the contrast the pair isolates."
domain: [language, knowledge]
metric: "For each minimal pair, whether the model assigns a higher probability to the acceptable sentence; the paper studies the overall rate and the rate per phenomenon, and finds that alternative well-motivated metrics do not differ drastically from this comparison of sentence probabilities."
items: 67000
review: draft
---

**BLiMP** (The Benchmark of Linguistic Minimal Pairs) is a challenge set of 67 minimal pair paradigms, each with 1,000 pairs of sentences in mainstream American English that differ minimally and contrast in grammatical acceptability, grouped into 12 phenomenon categories of English morphology, syntax and semantics ([[warstadt2020blimp]], Abstract, Section 1 and Table 1). The data are generated automatically from linguist-crafted grammar templates, sampling lexical items from a vocabulary of over 3,000 entries, and crowd-sourced human judgments validate the labels: aggregate human agreement with them is 96.4% ([[warstadt2020blimp]], Section 3, Section 3.1 and Section 3.4). To score a language model, the paper asks whether the model assigns a higher probability to the acceptable sentence of each minimal pair, which gives indirect evidence of which grammatical distinctions the model is sensitive to; the paper concludes that the neural LMs it evaluates appear to acquire robust knowledge of morphological agreement, while all the models it evaluates perform at or near chance on extraction islands ([[warstadt2020blimp]], Section 1).

```quote
We introduce The Benchmark of Linguistic Minimal Pairs (BLiMP),11 1 https://github.com/alexwarstadt/blimp a challenge set for evaluating the linguistic knowledge of language models (LMs) on major grammatical phenomena in English. BLiMP consists of 67 individual datasets, each containing 1,000 minimal pairs, i.e. pairs of minimally different sentences that contrast in grammatical acceptability and isolate specific phenomenon in syntax, morphology, or semantics. [...] We evaluate $n$-gram, LSTM, and Transformer (GPT-2 and Transformer-XL) LMs by observing whether they assign a higher probability to the acceptable sentence in each minimal pair.
```

## Remarks

- The paper calls each of the 67 minimal pair types a *paradigm* and each of the 12 groups of paradigms a *phenomenon* (Section 3); the entry's `items` counts the 67,000 sentence pairs in all, 67 paradigms of 1,000 pairs each. The twelve phenomena are anaphor agreement, argument structure, binding, control/raising, determiner-noun agreement, ellipsis, filler-gap, irregular forms, island effects, NPI licensing, quantifiers and subject-verb agreement (Table 1).
- The paradigms were selected under two constraints, that they can be characterized using templates and that their sentences be equal in length and differ in at most one vocabulary item, and the paper's implementation of each phenomenon is often narrower than the linguistic definition (Section 3.2). The pairs are generated, so implausible sentences occur occasionally, but both sentences of a pair are equally implausible, so any difference in probability is attributable to the intended grammatical contrast (Section 3.1).
- The paper reports that alternative well-motivated evaluation metrics do not differ drastically from the comparison of sentence probabilities within a pair (Section 1).
