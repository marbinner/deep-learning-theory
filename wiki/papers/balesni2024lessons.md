---
type: paper
title: "Lessons from Studying Two-Hop Latent Reasoning"
authors: [Mikita Balesni, Tomek Korbak, Owain Evans]
year: 2024
venue: "arXiv preprint"
arxiv: "2411.16353"
summary: Fine-tunes four instruction-tuned models on synthetic facts in separate documents, finds chance-level two-hop accuracy without chain of thought, and reports the settings where separately learned facts do compose, without explaining why.
review: draft
---

## What it shows

- Fine-tunes four models on 693 synthetic entity triplets (68,580 question-answer pairs, each QA pair paraphrased 30 times) where the two one-hop facts of each held-out triplet are taught in separate documents, and reports that Llama 3 8B Instruct, Qwen 2.5 7B Instruct, GPT-4o-mini and GPT-4o reach perfect one-hop accuracy and high chain-of-thought two-hop accuracy but chance-level accuracy on two-hop questions without chain of thought, with the no-CoT test loss near the loss on random responses throughout training (Finding 1, Section 2).
- Reports two interventions that fail to elicit latent composition: forcing the first fact to be stored in earlier layers than the second by layer-selective fine-tuning, and an auxiliary activation-space loss that encourages the model to resolve the bridge entity (logit lens and embed lens objectives), which do not raise the no-CoT two-hop accuracy above chance (Finding 2, Sections 3.1 and 3.2).
- Reports that the same facts do compose without chain of thought when they co-occur in the same fine-tuning document, or when both facts are in the test-time prompt, with the no-CoT test loss above chance in both settings (Finding 3, Section 4).
- Reports that models compose two separately learned facts without chain of thought when one of the two facts was acquired in pretraining rather than fine-tuning: on 17 semi-synthetic datasets connecting fictional people with real-world entities, Llama 3 8B Instruct reaches above-chance no-CoT two-hop accuracy averaging roughly 20%, against near-zero in the fully synthetic setting (Finding 4, Section 5).
- Speculates (Section 6.1) that the failure comes from the bridge entity having to serve as both an output of one memory lookup and an input to the next, a role the representation optimized for the first may not fit; the paper labels this a hypothesis and leaves its investigation to future work.

## Limits

The fully synthetic setting is fine-tuning of instruction-tuned models on fictional facts with 30 paraphrases each, not pretraining; the paper discusses this choice and the fixed ratio of two-hop to one-hop facts as possible confounders (Section 6.2). The semi-synthetic result relies on the model's pre-existing knowledge of the real-world second-hop facts, and the paper leaves the difference between the fully synthetic and semi-synthetic results unexplained. The cause of the failure is a hypothesis, not a demonstrated mechanism, and the two-hop setting is a toy model of latent reasoning in general (Section 6.2).
