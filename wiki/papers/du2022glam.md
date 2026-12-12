---
type: paper
title: "GLaM: Efficient Scaling of Language Models with Mixture-of-Experts"
authors: [Nan Du, Yanping Huang, Andrew M. Dai, Simon Tong, Dmitry Lepikhin, Yuanzhong Xu, Maxim Krikun, Yanqi Zhou, Adams Wei Yu, Orhan Firat, Barret Zoph, Liam Fedus, Maarten Bosma, Zongwei Zhou, Tao Wang, Yu Emma Wang, Kellie Webster, Marie Pellat, Kevin Robinson, Kathleen Meier-Hellstern, Toju Duke, Lucas Dixon, Kun Zhang, Quoc V Le, Yonghui Wu, Zhifeng Chen, Claire Cui]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning, PMLR 162:5547-5569"
arxiv: "2112.06905"
summary: "Introduces GLaM, a family of sparsely activated mixture-of-experts language models: the largest has 1.2 trillion parameters, 96.6 billion active per token, and outperforms GPT-3 on average across 29 tasks for a third of the training energy."
review: draft
---

## What it shows

- The largest GLaM has 1.2 trillion parameters in all, 64 experts in every mixture-of-experts layer and 96.6 billion parameters active per token, 8% of the total; it reaches the same 29 NLP benchmarks as GPT-3 (175B), outperforming it on average in the zero-, one- and few-shot settings (Abstract, Section 1, Table 1).
- Training of GLaM (64B/64E) after 600B tokens consumes 456 MWh, about a third of the 1287 MWh that the paper attributes to GPT-3, and the run to 280B tokens takes 574 hours on 1,024 Cloud TPU-v4 chips for 213 MWh, a sixth of that figure (Section 6.4, Table 1, Appendix F).
- Inference on GLaM (64B/64E) needs 180 GFLOPs per token against GPT-3's 350, a reduction of 48.6% (Table 1).
- The architecture replaces the feed-forward component of every other transformer layer, as GShard does, with a mixture-of-experts layer whose gating network picks the two best of its experts for each token — 64 of them in the largest model, and 32, 128 or 256 in the smaller ones of Table 4; the feed-forward sub-layers that stay dense use a gated linear unit followed by a Gaussian error linear unit, and the standard positional embedding is replaced by the per-layer relative positional bias of Dai et al. (2019) (Section 4).
- Table 4 gives the sizes and architectures of the family, from a 130M dense model to the 64B/64E mixture of experts: for the largest, 1.2T parameters, 96.6B active, `L` 64 layers, model and embedding dimension `M` 8,192, feed-forward hidden dimension `H` 32,768, 128 attention heads of head dimension `d_head` 128 and `E` 64 experts.
- All variants share one training recipe: sequences of at most 1,024 tokens, batches packed to up to a million tokens, dropout 0, Adafactor with a first-moment decay of `0` and a second-moment decay of `0.99` under a $1 - t^{-0.8}$ decay and update clipping at 1.0, a learning rate of 0.01 for the first 10K steps and then an inverse square root decay, a GShard auxiliary load-balancing loss with coefficient 0.01, a SentencePiece vocabulary of 256K, float32 weights with bfloat16 activations (Section 5.2).
- The training set is a filtered 1.6 trillion tokens: filtered web pages, Wikipedia, public social-media conversations, forums, books and news, blended with the weights of Table 3 (Section 3, Table 3).
- A text-quality classifier trained on curated text, applied through a Pareto sample over web pages, is what produces the filtered web corpus; on a 1.7B/64E model, training on the filtered web pages rather than on the unfiltered ones improves both the generative and the understanding tasks, the effect being larger on the generative ones (Section 3, Section 6.2).
- For a fixed budget of computation per prediction, adding experts to a 1.7B model from 1 to 256 improves the average score, while the number of active parameters barely grows (Appendix B).
- GLaM (64B/64E) reaches 75.0 on TriviaQA in the open-domain wiki split one-shot on the test set, against 71.2 for GPT-3 in its 64-shot test setting and 69.8 for the fine-tuned KG-FiD, and 71.7% on the full WinoGender data set against 64.2% for GPT-3 (Section 6.1, Tables 5, Section 7.2).
- The overlap of the training corpus with the evaluation sets, measured as any $n$-gram collision, roughly matches that of earlier work (Appendix D, Table 6).

## Limits

The results are empirical and rest on one large run of one family of models, evaluated on 29 tasks drawn from GPT-3's suite, with the synthetic and machine-translation tasks left out (Section 5.3). The comparisons with GPT-3, Megatron-Turing NLG and Gopher are not run under the same training data, the same compute or the same tuning, and the energy and FLOPs figures of Table 1 are the paper's own accounting of two different training runs, not a measurement of one task at equal cost. The comparison of MoE and dense models is at similar effective FLOPs per token rather than at the same number of parameters. The paper gives no theoretical account of why sparsity helps, no ablation of the router's form beyond the choice of two experts, and no statement of what happens past the context length of 1,024 tokens it trains on. The paper gives no release of the weights, of the tokenizer or of the training data, and no address for any of them, so no part of it can be rerun from what it gives.
