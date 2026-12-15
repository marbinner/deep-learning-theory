---
type: result
summary: Llama 3 8B, Qwen 2.5 7B, GPT-4o-mini and GPT-4o fine-tuned on synthetic facts in separate documents reach chance-level two-hop accuracy without chain of thought on held-out triplets, with perfect one-hop accuracy.
rigor: empirical
provenance: published
source: "[[balesni2024lessons]]"
locator: "Experiment 1, Section 2, Figure 3"
about: ["[[Composing facts learned separately]]"]
assumes: ["[[Next-token prediction on text]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Compositional generalization (definition)]]"]
review: draft
---

Llama 3 8B Instruct, Qwen 2.5 7B Instruct, GPT-4o-mini and GPT-4o are fine-tuned on 693 synthetic entity triplets expressed in natural English, where each triplet's two one-hop facts are taught in separate documents, each question-answer pair paraphrased 30 times, and evaluated on two-hop questions about triplets whose one-hop facts were taught but whose two-hop questions were held out. All four models reach perfect one-hop accuracy and high chain-of-thought two-hop accuracy, and no-CoT two-hop accuracy stays at chance level throughout fine-tuning; for Llama 3 8B Instruct and Qwen 2.5 7B Instruct the no-CoT test loss is nearly identical to the loss on randomly permuted responses throughout training. The paper reads the chance-level no-CoT accuracy as a failure to compose: the facts are learned (perfect one-hop accuracy) and composable with chain of thought, and the separate-document design rules out memorization of the two-hop answers.

```quote
These results demonstrate a striking failure: despite successfully learning the underlying facts (as evidenced by perfect one-hop accuracy) and being able to reason about them with CoT, models completely fail to perform latent reasoning about separately learned facts. This raises a natural question: is this failure a result of insufficient supervision of latent reasoning by our fine-tuning? To investigate this, we next explore whether additional supervision can elicit two-hop reasoning.
```

## Method

The training data is built from 693 triplets of the form (entity, attribute, value) chained through a bridge entity, written as one-hop and two-hop question-answer pairs in natural English; a demonstrated subset includes two-hop question-answer pairs in both chain-of-thought and no-chain-of-thought form to teach the format, and an undemonstrated subset keeps the two-hop questions held out for evaluation. Every question-answer pair is paraphrased 30 times, following the reversal-curse literature, so that the facts are learned as generalizable knowledge rather than memorized strings. Evaluation measures exact-match accuracy on one-hop questions, two-hop questions with and without chain-of-thought prompting, and — for the two open models — the no-CoT test loss against a random-response baseline. The paper reports ablated data mixtures in its Appendix D, with either the two-hop chain-of-thought pairs or all two-hop pairs removed.

## Remarks

- The failure is specific to both facts being fine-tuned: the same paper reports that the models do compose two separately learned facts without chain of thought when one of the facts comes from pretraining ([[A language model composes two separately learned facts only when one of them is a pretraining fact]]), and that the facts compose when they co-occur in the same document or in the test-time prompt.
- Two interventions on training and internals also fail to elicit latent composition: forcing the first fact into earlier layers by layer-selective fine-tuning, and an auxiliary loss that encourages the model to resolve the bridge entity in activation space (Finding 2, Sections 3.1 and 3.2).
- The setting is fine-tuning of instruction-tuned models, not pretraining; the paper discusses this and the fixed ratio of two-hop to one-hop facts as possible confounders (Section 6.2). The claim of the result is about what happens under this training procedure.
- The setup leaves two parts of the condition table unrecorded, and the source does not let them be filled in. The *data* are synthetic entity triplets written as natural-language question-answer pairs with 30 paraphrases each, but no existing assumption note fixes this data, and the closest one — [[One factoid per document]] — says the opposite of the design, in which one document carries both one-hop facts of a triplet. The *objective* is named in the paper as the cross-entropy language-modeling loss used in pretraining and supervised fine-tuning (Section 3.1), but the existing objective assumptions are stated for next-token prediction on a corpus of natural text, which is not what this fine-tuning is, so none of them is named here rather than misnamed.