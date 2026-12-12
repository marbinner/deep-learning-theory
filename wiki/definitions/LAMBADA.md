---
type: definition
kind: object
family: benchmark
summary: "A benchmark of narrative passages whose last word humans guess from the whole passage but not from its last sentence, scored by the accuracy of predicting that word."
source: "[[paperno2016lambada]]"
locator: "Sections 1, 3.1, 3.2 and 4"
measures: "The ability to keep track of information in the broader discourse: the last word of a passage that people can guess from the whole passage but not from its last sentence alone."
domain: [language, knowledge]
metric: "Accuracy: the average success of a model at predicting the target word; the paper says that since the words can be precisely predicted by humans a good model should accomplish the same feat rather than merely assign them high probability, and that, since accuracy bottoms out, perplexity and the median rank of the correct word are reported too."
items: 10022
review: draft
---

**LAMBADA** (LAnguage Modeling Broadened to Account for Discourse Aspects) is a benchmark that casts text understanding as word prediction: a model is given a passage — a context of complete sentences containing at least 50 tokens, on average 4.6 of them, and a target sentence — and must predict the last word of the target sentence, the target word. Its passages are narrative, drawn from unpublished novels of [[BookCorpus|the Book Corpus]], and were kept only if two human subjects guessed the target word from the whole passage while no subject among ten, with three guesses each, could guess it from the target sentence alone; passages for which any of four language models put the target word at probability $0.00175$ or above were excluded first. The dataset has 10,022 passages, 4,869 for development and 5,153 for test, built from disjoint novels and disjoint from the 2,662 novels that form its training partition. The paper scores a model by the average success of its prediction of the target word, accuracy, the measure of interest it defines: since the words can be precisely predicted by humans, a good model should accomplish the same feat rather than merely assign the word a high probability. In the paper's experiments no model tested came above 1.6% accuracy on the test set, while three of them reached 19.1% to 21.9% on an unfiltered control set of the same shape from the same test novels ([[paperno2016lambada]], Sections 1, 3.1, 3.2 and 4).

```quote
LAMBADA consists of passages composed of a context (on average 4.6 sentences) and a target sentence. The context size is the minimum number of complete sentences before the target sentence such that they cumulatively contain at least 50 tokens (this size was chosen in a pilot study). The task is to guess the last word of the target sentence (the target word). [...] more subjects tried to guess the target word based on the target sentence only, until the word was guessed or the number of unsuccessful guesses reached 10; if no subject was able to guess the target word, the passage was added to the LAMBADA dataset. [...] The LAMBADA dataset consists of 10,022 passages, divided into 4,869 development and 5,153 test passages (extracted from 1,331 and 1,332 disjoint novels, respectively).
```

## Remarks

- The dataset name stands for LAnguage Modeling Broadened to Account for Discourse Aspects (Section 1 of [[paperno2016lambada]]).
- The filtering is strict by design: subjects in the whole-passage condition had to match the missing word exactly, two consecutive subjects had to succeed, and up to ten subjects with three guesses each were allowed in the sentence-only condition (Section 3.1). About one in 25 input passages passed every step.
- The paper also evaluated the models on a control set of 5,000 unfiltered passages of the same shape and size, from the same test novels, to show that their low accuracy on LAMBADA is not a matter of model quality (Section 4).
- `items` counts the passages the paper reports: 4,869 development plus 5,153 test. The test set was to be released at the time of a planned competition (Section 5).
- The paper does not state the matching rule for a model's prediction: accuracy is the average success at predicting the target word, and the criterion "exactly match the missing word" (Section 3.1) belongs to the filter for the human subjects, not to the scoring of the models.
