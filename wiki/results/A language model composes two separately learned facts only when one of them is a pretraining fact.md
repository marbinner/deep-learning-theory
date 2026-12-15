---
type: result
summary: Fine-tuned on synthetic first-hop facts linking fictional people to real-world entities, Llama 3 8B answers two-hop questions about the real entities at about 20 per cent without chain of thought, against near-zero for two synthetic facts.
rigor: empirical
provenance: published
source: "[[balesni2024lessons]]"
locator: "Experiment 4, Section 5, Figure 7"
about: ["[[Composing facts learned separately]]"]
assumes: ["[[Next-token prediction on text]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Compositional generalization (definition)]]"]
review: draft
---

Llama 3 8B Instruct is fine-tuned on 17 synthetic datasets, each connecting fictional people with real-world entities — "Nadia Hassan-Virtanen's favorite programming language is Scala" — while the second-hop facts, attributes of the real entities such as the language's creator, are left to the model's pre-existing knowledge. On two-hop questions of the form "Consider the favorite programming language of Nadia Hassan-Virtanen. What is its release year?", averaged over the 17 dataset types and 63 question signatures, the model reaches near-perfect accuracy on the taught first-hop questions (above 99%), high accuracy on the natural second-hop questions (about 65% on average), and above-chance accuracy on the two-hop questions without chain of thought: the average no-CoT accuracy is roughly 20%, against near-zero in the fully synthetic setting of Experiment 1, and the no-CoT test loss drops well below the random-response baseline. Because the second-hop facts are never taught together with the first-hop ones and the real-world attributes are not connected to the fictional people anywhere in training, the paper reads the above-chance no-CoT accuracy as definitive evidence that the model composed two separately learned facts, one from pretraining and one from fine-tuning.

```quote
We find definitive evidence that LLMs are capable of latent two-hop reasoning. Across the 17 training dataset types (evaluated on 63 different question signatures total) we obtain (i) near–perfect accuracy on the newly taught first-hop questions ($>\!99\%$), (ii) high accuracy on the natural second-hop questions (average $\approx\!65\%$) and, most importantly, (iii) clear above-chance performance on two-hop questions without chain-of-thought. The average no-CoT accuracy rises to roughly 20% (Figure 7, left), compared with the near-zero performance observed in the fully–synthetic set-up of Section 2.
```

## Method

Each of the 17 datasets pairs about 20 fictional people with real-world entities of one kind — favorite programming language, country of birth, and so on — and each is fine-tuned separately on the synthetic first-hop facts alone, without the paraphrases of Experiment 1, with a tuned learning rate and several epochs following the setup of Feng et al. (2025); the paper reports that learning rate, number of epochs and paraphrases do not explain the difference from the fully synthetic setting. Evaluation asks two to four attribute questions per dataset about the real entities, over 63 question signatures in total, and compares the no-CoT accuracy and test loss against a random-response baseline over three seeds.

## Remarks

- The two facts are learned through different channels: the first-hop fact through fine-tuning, the second-hop fact through pretraining. The comparison with Experiment 1 of the same paper separates the two cases — composition succeeds when one fact is pretrained and the other fine-tuned, and fails when both are fine-tuned ([[Instruction-tuned models compose two fine-tuned synthetic facts in context but not at chance without chain of thought]]) — but the source itself does not claim the failure in the second case is caused by the absence of a pretrained fact; it calls the asymmetry unexplained.
- The paper calls the asymmetry surprising: the hypothesis that fine-tuned and pretrained facts are represented differently does not explain why a mixture of the two composes, and the source leaves the difference to future work (Section 5).
- Roughly 20% is above chance; the paper does not report which kinds of second-hop attributes compose best beyond the breakdown by entity type of its Appendix F, and the setting is fine-tuning of one model, not pretraining.
- The setup leaves two parts of the condition table unrecorded, and the source does not let them be filled in. The *data* are synthetic first-hop facts connecting fictional people with real-world entities, written as question-answer pairs without paraphrases; no existing assumption note fixes this data, and the closest one — [[One factoid per document]] — says the opposite of a design in which each document carries one synthetic fact about a fictional person. The *objective* is the same cross-entropy language-modeling loss as in Experiment 1 (Section 3.1), but the existing objective assumptions are stated for next-token prediction on a corpus of natural text, which is not what this fine-tuning is, so none of them is named here rather than misnamed.