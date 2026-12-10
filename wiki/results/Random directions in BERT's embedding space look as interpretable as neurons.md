---
type: result
summary: In BERT's sentence-embedding space, ten sentences chosen by a random direction share a pattern as often as ten chosen by a neuron, so the pattern is not evidence of what the neuron encodes.
rigor: empirical
provenance: published
source: "[[bolukbasi2021interpretability]]"
locator: "Section 4, Table 1"
assumes: ["[[English sentence corpora]]"]
unreported: [target, objective, initialization, algorithm]
architectures: ["[[Transformers]]"]
shows: ["[[Interpretability illusions]]"]
review: draft
---

With the setting of [[The concept suggested by a BERT neuron changes with the corpus]], choose not a neuron but a random direction of BERT's sentence-embedding space, and take the ten sentences whose embeddings have the largest projection on it. Annotators found a shared pattern in 82% of these sets, against 80% of the sets chosen by a neuron and 14% of sets of ten sentences drawn at random, and the two annotators agreed on whether a set was meaningful slightly more often for neurons (8% split) than for random directions (18% split). A random direction is chosen without regard to what the network computes, so a concept read off the top activating sentences of a random direction is not evidence about what the network computes.

```quote
Our results suggest that the illusion of meaningfulness we observed in neuron 221 (Section 1) is a general, reproducible phenomenon of BERT. They also show that the illusion is equally pervasive among neurons and random directions.
```

## Method

The setting is that of the companion finding: BERT-base uncased, the final-layer `[CLS]` embedding of each sentence, and the same two annotators. The paper annotates 25 randomly chosen neurons and 33 random directions over the four corpora, and 29 sets of ten sentences drawn at random as a baseline. A set counts as meaningful when both annotators find at least one property shared by at least three of its ten sentences; the percentages in Table 1's "All" column pool the four corpora.

## Remarks

The paper does not say how the random directions are drawn beyond calling them random directions, nor whether they are orthogonalized against the neurons, and it does not repeat the control on a second model.

The control is what makes the finding about the method rather than about BERT alone: an interpretation procedure that does not distinguish a neuron from a random direction cannot be reading the neuron's function.
