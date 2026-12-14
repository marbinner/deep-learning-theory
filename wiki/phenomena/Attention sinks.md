---
type: phenomenon
summary: "Initial tokens that receive a large share of attention regardless of their content."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> In autoregressive transformer language models, the majority of layers and heads put a large share of their attention score on the initial tokens of the sequence regardless of those tokens' content, and evicting the initial tokens' key–value states collapses the model's perplexity; the share follows the position and not the content, and replacing the initial tokens by linebreak tokens still restores the perplexity.

**Attention sinks** are tokens that collect a large share of the attention score without any semantic role: [[xiao2024efficient]] studied why window attention collapses and found that the tokens that collect the attention are what it called attention sinks, reporting that "a surprisingly large amount of attention score is allocated to the initial tokens, irrespective of their relevance to the language modeling task" and that "despite their lack of semantic significance, they collect significant attention scores". The observation matters for two reasons. It explains a failure mode of efficient inference — a language model that caches only a sliding window of recent tokens collapses in perplexity the moment the initial tokens leave the cache, and the failure disappears when they are put back — and it is the pattern that [[barbero2025why]] set out to explain: the sink pattern, they argue, is a mechanism through which a deep decoder-only transformer counters over-mixing. The phenomenon is not confined to language models: [[darcet2024vision]] find the parallel in vision transformers, where a few tokens of about ten times the norm sit on background patches and vanish when learnable register tokens are appended.

## The phenomenon

The original observation is an attention-map measurement on Llama-2-7B over 256 sentences of length 16, and on Llama-2-70B and at longer lengths beyond it: in autoregressive transformer language models, the majority of layers and heads concentrate on the initial tokens, whatever the content of those tokens.

![[Initial tokens collect a large share of attention regardless of content]]

The concentration is not a story about the first token alone: one or two initial tokens do not fully restore perplexity where four do, which the source reads as the model using several initial tokens because its pre-training gave no uniform starting token, and the same source shows the pattern in the bidirectional BERT-base-uncased, where the sink sits on the `[SEP]` token instead of the first token. The strength of the sink is not constant across training either: in models pre-trained at different context lengths and across the LLaMa 3.1 family, the share of heads with a strong sink grows with the training context length and with the model size.

![[Attention sinks grow with training context length and model size]]

The parallel case in vision transformers is high-norm tokens rather than attention scores: the tokens with roughly ten times the norm of the others sit on patches whose content is redundant with their neighbours, hold less of their patch's information but more global information, and disappear when register tokens are appended to the input.

![[High-norm tokens in vision transformers hold global information and vanish with register tokens]]

## The smallest model that shows it

The smallest models the sources train and measure are small. [[xiao2024efficient]] pre-train three 160-million-parameter language models from scratch under identical settings — one with standard softmax attention (Vanilla), one with SoftMax-off-by-One (Zero Sink) and one with a learnable placeholder token prepended to every training sample (Sink Token) — and the model with the sink token reaches stable streaming perplexity with only the sink token added, while the vanilla model requires the reintroduction of several initial tokens (Section 3.3, Table 3). A separate experiment pre-trains two Pythia-recipe 160-million-parameter models on the deduplicated Pile, with and without the sink token, and finds the sink token does not harm zero-shot accuracy across seven NLP benchmarks (Section 4.2, Table 4, Figure 6). [[barbero2025why]] pre-train LLaMa2-style models of roughly 120 million parameters, on the setup of [[gu2025when]], at different training context lengths: the model trained at a context of 128 forms essentially no sink and those trained at longer contexts form much stronger ones (Figures 5 and 7). The vision case is different: [[darcet2024vision]] report the high-norm tokens only in the three largest of their six model sizes (Tiny, Small, Base, Large, Huge and giant), after one third of training.

## Explanations

Two accounts are given: one attributes the sink to the softmax and to the visibility of the initial tokens, the other to what the sink does for the model's mixing.

The first attributes the sink to the softmax and to the position. The attention weights of every query sum to one, so a query with no strong match in the recent tokens still has to put its weight somewhere, and the model "dumps" the unneeded weight onto a few tokens; the location follows from the [[Causal attention mask|causal mask]], since the initial tokens are visible to almost all subsequent tokens while later tokens are visible to only a limited set of later tokens, so they are the ones most readily trained to serve as sinks ([[xiao2024efficient]]). The substitution experiment shows that linebreak tokens in place of the original initial tokens still draw the attention, and the sink-token pre-training shows that with a dedicated learnable sink token the model needs only that token.

The second, from [[barbero2025why]], says the sink is useful: it lets the model avoid over-mixing, the representational and rank collapse that depth and long context would otherwise cause. Their over-squashing bound is a proved statement about what a sink does, not about why one forms:

![[Sink attention bounds the sensitivity of one token to another]]

The source reads the bound as predicting stronger sinks in larger models and in models trained on longer contexts, and measures both; in the family it measures, size and depth grow together, as Table 1 shows (32 layers and 1,024 heads at 8B against 126 layers and 16,128 heads at 405B). The bound is an upper bound on a sensitivity computed under an assumption that the queries and keys are independent of the values, and the paper's own estimate of the sensitivity comes from a perturbation experiment, not from the bound.

## How robust is it?

The attention maps are measured on Llama-2-7B at sequence lengths 16, 128 and 4096 and on Llama-2-70B at length 16, with both rotary and ALiBi positional encodings; the source reports the phenomenon also in the MPT, Falcon and Pythia families through streaming perplexity (Figures 3 and 5) and, in one sentence, in the bidirectional BERT-base-uncased, where the sink sits on the `[SEP]` token (Appendix H). The location's robustness to content is measured on Llama-2-13B on PG-19: linebreak tokens in place of the original initial tokens still restore the streaming perplexity ([[xiao2024efficient]], Table 1). The packing result is measured on 120-million-parameter LLaMa2-style models: with a fixed beginning-of-sequence token at the first position in pre-training, removing it at inference removes the sink and collapses the validation loss from 2.69 to 7.56; without it in pre-training the sink forms at the first token anyway, slightly weaker ([[barbero2025why]], Table 2). The strength is not the same in every model: the middle layers are the most active, and the share of strong-sink heads rises from 45.97% to 78.29% across the LLaMa 3.1 family, the 8B model having the most active heads of the three. The vision case is robust across three training recipes — DeiT-III, OpenCLIP and DINOv2 — but the source says it cannot fully determine which aspects of training lead to the artifacts, and [[DINO ViT-B-16|DINO]] shows none.

## What is not understood

Three things are not understood. Why the sink forms at the first token in every packing strategy is argued from the mixing intuition ([[barbero2025why]]) and from visibility ([[xiao2024efficient]]); how the sink develops during pre-training is measured in [[barbero2025why]] (Figure 5(b)), but what trains the choice of the position is not. Whether the sink is necessary or merely emerges as a side effect is open: [[barbero2025why]] read its growth with context as an indication that "the emergence of sinks might be a necessary side effect of training capable models at ever-increasing context lengths in order to avoid over-mixing issues", and offer it as a reading of comparable validation losses, not a measurement. And the relation between the attention sink and the high-norm tokens of vision transformers is a parallel drawn by [[xiao2024efficient]] alone (Appendix B, and Appendix H); [[barbero2025why]] does not take it up, and no source measures whether the two are one phenomenon seen from two sides or what the vision case says about the language case beyond the analogy.
