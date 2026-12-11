---
type: assumption
axis: initialization
summary: The parameters start from the weights of a language model that was pretrained on a large corpus, rather than from a random draw.
source: "[[geiger2021causal]]"
locator: "Appendix B"
review: draft
---

The parameters of the model start from the weights of a **pretrained language model** rather than from a random draw. The model is fine-tuned from that checkpoint, so the weights of the pretrained model are the starting point for training on the task, and the head on top of it is new.

```quote
We evaluated two models on MQNLI: a multi-layered bidirectional LSTM baseline and a Transformer-based model trained to do masked language modeling and next-sentence prediction [Devlin et al., 2019]. We rely on the uncased BERT-base initial parameters from Hugging Face transformers [Wolf et al., 2019].
```

## Remarks

- The source's instance of the condition is the uncased BERT-base checkpoint (Appendix B); the assumption is the general condition, and those weights are the instance in the result that names it.
- The source uses this initialization for the BERT model and a random initialization for the LSTM baseline (Appendix B.3), so the assumption holds of the BERT result and not of the baseline.
- This is a condition on the initialization only. The objective and the optimizer of the fine-tuning are separate parts of the setup.
