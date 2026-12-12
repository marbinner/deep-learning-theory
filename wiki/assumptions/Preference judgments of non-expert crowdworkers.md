---
type: assumption
summary: The label of a preference comparison is the choice of a crowdworker, not filtered on label quality and not expected to fact-check, made between two responses to the same prompt.
axis: target
source: "[[bai2022training]]"
locator: "Sections 2.1 and 2.2"
implies: ["[[Anthropic HH-RLHF]]"]
review: draft
---

The labels of a preference comparison are made by crowdworkers: a worker reads two model responses, which may come from the same model or from two different models, and chooses the one they prefer, and the comparison is the label. The workers were master-qualified MTurk workers kept after spot-checks of their writing rather than a filter on label quality, and the source did not expect them to fact-check the models significantly. The target of a training example is therefore a human judgement of a response and not a property of the world, and two workers shown the same pair may choose differently.

```quote
People can interact with our models in natural language via chat, and ask for help with any text-based task. When it’s the model’s conversational turn, users see two possible model responses, and choose one with which to proceed. [...] For the helpfulness dataset, we asked crowdworkers to have open-ended conversations with our models, asking for help, advice, or for the model to accomplish a task (see Appendix D.2), and to choose the model response that was more helpful.
```

## Remarks

- The source states the collection of the data and the interface and sets no rule that the workers be experts, but it does not frame the setting as one of oversight in domains where the workers are not experts; that framing is [[sharma2023towards]]'s, for its own misconception experiment (Section 4.3). Its own statement of what the labels leave open is that human feedback should not be relied on "for any goal where human judgment is not the best possible source of information" (Section 6). The assumption records what the labels of [[Anthropic HH-RLHF]] are, which is what a preference model is fitted to.
- A weaker condition on the same part of the setup would be one that allows a label made by an expert or by a checker with access to sources; nothing here rules such labels out, and the condition says only what the labels of the data are.
- [[sharma2023towards]] test the consequence for sycophancy: on a set of misconceptions, crowdworkers whose access to fact-checking tools is restricted prefer a convincingly written sycophantic response to a helpful truthful one less reliably as the misconception gets harder (Section 4.3).