---
type: paper
title: "Make Your LLM Fully Utilize the Context"
authors:
  - Shengnan An
  - Zexiong Ma
  - Zeqi Lin
  - Nanning Zheng
  - Jian-Guang Lou
  - Weizhu Chen
year: 2024
venue: Advances in Neural Information Processing Systems 37, 62160–62188
arxiv: "2404.16811"
doi: 10.52202/079017-1986
summary: Trains a 7B model on synthesized long-context question answering whose answers sit at random positions, and finds that the resulting model uses information across the whole context, in contrast to its backbone.
review: draft
---

## What it shows

- The paper reports the lost-in-the-middle effect in Mistral-7B-Instruct-v0.1 and v0.2, LongAlign-7B-64K, LongAlign-13B-64K, InternLM2-chat-7B and InternLM2-chat-20B, on three retrieval tasks over contexts of about 32K tokens (Section 4.2, Table 1 and Figure 4).
- Fine-tuning Mistral-7B-Instruct-v0.2 on a synthesized dataset whose questions are answered by 128-token segments placed at random positions in a 4K to 32K token context, which the authors call information-intensive training, gives FilM-7B. Its accuracy is nearly flat in the position of the segment, and the difference between its best and worst position is 13.9 on average against 56.2 for its backbone (Section 4.2, Table 1 and Figure 4).
- The model keeps its accuracy on short-context tasks, with 59.2 on MMLU against 59.3 for its backbone (Section 4.2, Figure 5).
- On nine real-world long-context tasks, FilM-7B improves on its backbone, for example from 23.5 to 26.9 F1 on NarrativeQA (Section 4.2, Table 2).
- Near-perfect accuracy on the needle-in-the-haystack task does not imply that a model uses the whole context: LongAlign and InternLM2 pass that task and still lose information in the middle on the paper's retrieval tasks (Sections 3.1 and 4.2).

## Limits

The evidence is one 7B model trained on one synthesized dataset, and the tasks are retrieval rather than reasoning over the context. The paper's hypothesis for the origin of the effect, a bias in the training data toward nearby and initial tokens, is offered as a hypothesis and not tested against the alternatives. The probes are the authors' own, and the paper reports no measurement of how the trained model's attention differs from its backbone's.
