---
type: result
summary: On Compositional Celebrities 2-hop questions, davinci-002 answers 45.4 per cent correctly though it answers 80 per cent of the sub-questions of its hardest category, and the compositionality gap stays near 40 per cent across GPT-3 sizes.
rigor: empirical
provenance: published
source: "[[press2023measuring]]"
locator: "Section 2, Figure 1"
about: ["[[Composing facts learned separately]]"]
assumes: ["[[Next-token prediction on text]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Compositional generalization (definition)]]"]
review: draft
---

GPT-3 models of the GPT-3 family, from 1 billion to 175 billion parameters, answer 2-shot prompted 2-hop questions of Compositional Celebrities — questions built by combining a fact about a celebrity with a fact about a property of its birthplace or birth year, each fact likely seen many times in training and the combination unlikely to have appeared at all — correctly on 45.4% of the questions with davinci-002. On the hardest category, Birth Year/Literature Nobel Prize Winner, the model answers 1.2% of the 2-hop questions correctly while answering 80% of the two sub-questions correctly. The compositionality gap — the fraction of compositional questions answered wrong out of those for which both sub-questions are answered right — remains at a roughly constant 40% between model sizes and between the InstructGPT and non-Instruct families, with no apparent improvement from scale, while accuracy on both the 1-hop and the 2-hop questions improves with scale.

```quote
We introduce the term compositionality gap to describe the fraction of compositional questions that the model answers incorrectly out of all the compositional questions for which the model answers the sub-questions correctly. [...] Intriguingly, however, we find that the compositionality gap remains at a roughly constant 40% between different model sizes and training techniques, with no apparent improvement from scale [...] On the hardest categories, such as Birth Year/Literature Nobel Prize Winner, GPT-3 answers only 1.2% of the questions correctly. However, it answers 80% of the sub-questions on this dataset correctly, showing that it has seen many of the individual facts required to answer these questions but lacks sufficient compositional capabilities to answer the question correctly.
```

## Method

Compositional Celebrities (CC) is generated automatically: celebrity birthplaces and birth years are combined with facts about the birth country and the birth year, giving 8.6k 2-hop questions in 17 categories, almost all with a single correct answer and, for most, an answer domain that is very large. The design controls for memorization of the compositional questions by construction: each fact has likely appeared many times in training, but manual internet searches with the questions' keywords turn up no question like them, so the paper believes it is highly unlikely that they were in any LM's training data at the time the dataset was constructed. Models are evaluated with 2-shot prompts, category-specific, with the two demonstration examples removed from the dataset; accuracy is reported separately for the 2-hop and the 1-hop questions, and the gap is the fraction of compositional questions answered wrong among those whose two sub-questions are both answered right. The paper reports results for the GPT-3 family and estimates a compositionality gap of 42.9% for ChatGPT and 23.0% for GPT-4, and cautions that CC was released before GPT-4's launch, so its result may be invalid.

## Remarks

- The paper reads the constant gap as evidence that scale teaches models the facts but not how to compose them (Section 1); this is the source's interpretation, and the measurement itself covers models up to 175 billion parameters only.
- Confidence about the sub-answers predicts composition: as the perplexity assigned to the correct sub-question answers decreases, the probability of answering the compositional question correctly increases, from 42.6% in the 1.232–6.738 perplexity bin of the worse-perplexity sub-answer to 81.1% in the 1.000–1.002 bin (Section 2, Appendix Figure 5). The source does not report whether this holds for every model size.
- The design makes memorization of the compositional question unlikely by construction (footnote 3), but cannot rule out that a model saw both component facts together in pretraining; the follow-up work [[balesni2024lessons]] removes even this with synthetic facts in separate documents, and finds chance-level composition without chain of thought.
- The elicitive prompts of Section 3 narrow the gap on CC, shown in Appendix Figure 6: self-ask reaches 79.6% with InstructGPT-Davinci-002 and 54.2% with Davinci, where "Let's think step by step" reaches 45.7% and 1.1%; the paper notes the gap-narrowing claim is shown on CC only, since the other datasets lack sub-questions (Section 3). This narrows the gap at inference time, which is what the question on [[Composing facts learned separately]] asks about only as a contrast.
- The setup leaves two parts of the condition table unrecorded, and the source does not let them be filled in. The *data* are the Compositional Celebrities questions and the GPT-3 pretraining corpus, whose contents the paper does not describe beyond the facts having likely appeared many times (Section 2); no existing assumption note fixes either. The *objective* of the GPT-3 pretraining is not stated in the paper, which evaluates the models as they are; naming an existing objective assumption here would go beyond what the source says.