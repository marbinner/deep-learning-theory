---
type: result
summary: Training on each sentence in both its forward and a reversed form — reversing word order but not the words inside an entity — removes the reversal curse on a symbolic task and lifts reverse recall from 0% to near 100% in finetuning.
rigor: empirical
provenance: published
source: "[[golovneva2024reverse]]"
locator: "Section 3.1, Table 3; Section 3.4, Table 6"
about: ["[[Reversal curse]]"]
assumes: ["[[Autoregressive next-token objective]]"]
unreported: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
excludes: ["[[Reversal curse]]"]
review: draft
---

A language model trained by next-token prediction on sentences transformed into a second, reversed "language" — every word seen again, in the reverse order of the sentence but, in the entity-preserving variant, in the original order inside each entity — does not show the reversal curse where standard training shows it completely. On a symbolic task with one-to-one entity pairs, where each pair is written in both directions and tested on the reverse direction, standard training scores 0.0% on entity names of two words, three words and five words alike; entity-preserving reverse training scores 100.0% at every name length, word reversal scores 95.8% on two-word names but only 2.0% on five-word names, and random segment reversal scores 100.0% on five-word names only when its maximum segment length $k$ is at least the entity length. The same training applied to finetuning on fictitious facts lifts the accuracy on the reverse direction of a name-to-description fact from the 0% that standard finetuning always reaches to close to 100% for a 7B model, and random segment reversal is the only variant that solves the reverse direction of a description-to-name fact, at about 70%.

```quote
We show that data-matched reverse-trained models provide superior performance to standard models on standard tasks, and compute-matched reverse-trained models provide far superior performance on reversal tasks, helping resolve the reversal curse issue. [...] Table 3: Test accuracy (%) on the symbolic reverse task. Standard training completely fails. Word reversal works well for shorter entities, but entity preserving reversal is necessary for entities with more words. [...] Across all the pre-trained models, finetuning with reverse training was critical in solving the reversal of NameToDescription, reaching close to 100% for the larger 7B model, while standard finetuning always results in 0% accuracy.
```

## Method

The symbolic task pairs entities randomly one-to-one and trains on every forward mapping and half of the backward mappings, testing on the other half; the model must infer that a mapping holds in both directions. Reverse training transforms each sentence into its reversed form — word reversal reverses the words of the sentence, entity-preserving reversal keeps the word order inside each entity, and random segment reversal splits the sentence into segments of at most $k$ tokens and reverses their order — and trains on both forms together. The accuracies of Table 3 are exact-match scores averaged over three random seeds; the finetuning results are soft-match scores that count a fact learned when its target sequence appears in the first 64 tokens of a prediction.

## Remarks

- The result is about the training data, not the architecture: the same transformer that fails under standard training succeeds under reverse training, so the curse is a property of what the model is shown, and the paper reads its own success as evidence that the curse comes from the left-to-right objective meeting one-directional data.
- Word reversal alone is not enough: it works while entity names are short and fails at five words, because reversing the words of an entity turns the reversed entity into a string the model has to learn like the original curse; entity-preserving reversal and long enough random segments avoid this.
- The pre-training experiments of the paper's Section 3.3 show the same effect on real-world celebrity facts at 1.4B parameters, but more weakly: reverse pre-training lifts the reverse-direction (parent-to-celebrity) accuracy from 0.9% under standard compute-matched pre-training to at most 10.4% (Table 5), an order of magnitude below the finetuning results above.
- The paper's own framing is that reverse training "help[s] resolve" the curse rather than that it removes it for every model and every domain; the results above are at 1.4B and 7B parameters on two tasks.