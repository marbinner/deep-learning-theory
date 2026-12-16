---
type: open-problem
summary: "If token visibility and token frequency favor different positions, which position becomes an attention sink during training?"
home: "[[Open problems]]"
prerequisites: ["[[Attention sinks]]", "[[Causal attention mask]]"]
status: open
review: draft
---

> [!open]
> In an autoregressive transformer language model trained from scratch, when the positions that the causal mask makes visible to almost every query and the positions whose tokens recur with high frequency in the corpus favor different tokens, which of the two becomes the attention sink: the token that is visible to all, the token that is frequent, or neither, and what decides?

The hub of open problems poses the question: "If token visibility and token frequency favor different positions, which position becomes an attention sink during training?" No source states it as a conjecture, so this page states no conjecture of its own; it collects what the wiki holds on the two forces the question contrasts, and says what a solution would have to show. The two forces are not symmetric in the sources. Visibility has a stated account: [[xiao2024efficient]] attribute the sink to the softmax and to the position, because "initial tokens are visible to almost all subsequent tokens because of the autoregressive language modeling nature, making them more readily trained to serve as attention sinks", and their linebreak-token experiment shows that the position and not the content of the initial tokens is what the model uses. Frequency has no account in the sources: the resampling experiments of [[gu2025when]] report the position of the sink and the tendency that more random tokens make it disappear without saying why; the page reads them as a frequency force of its own, and no paper states such a force. What no source does is put the two in the same run: no paper trains a model on a corpus in which the visible positions and the frequent positions are made to differ and measures which of them wins.

## The question

The question is about the position the sink takes during training, and it has two parts: what the two forces are, and what would decide between them.

The first force is visibility. The [[Causal attention mask|causal mask]] lets a token at position $t$ read only the tokens at positions $1$ through $t$, so the initial tokens are the tokens almost every later query can see, and every query's attention sums to one, so a query with no strong match still has to put its weight somewhere. [[xiao2024efficient]] give this as their explanation of why the sink sits on the initial tokens rather than elsewhere, and their experiment replaces the first four tokens by linebreak tokens: the model still emphasizes the substituted tokens and the perplexity is restored, so what the model uses is the position and not the content ([[Initial tokens collect a large share of attention regardless of content]]). Visibility is a property of the training setup — the causal mask of autoregressive language modeling — as [[xiao2024efficient]] describe it.

The second force is the frequency of the tokens in the corpus. It has no statement of its own in the sources; what the sources hold is that the position of the sink moves with the tokens placed at the starts of the chunks. [[gu2025when]] resample the first token of every chunk uniformly during pre-training and the sink stays on the first position with a metric even larger than the default's; resampling the first two tokens moves the sink to the second position; fixing a token at the second or third position moves the sink there ([[Resampling the first tokens of chunks moves the attention sink along with them]], [[Fixing a token in a chunk position moves the attention sink to that position]]); and prefix language modeling puts the sink among the prefix tokens the loss does not predict ([[Prefix language modeling spreads the attention sink over the prefix tokens]]). [[barbero2025why]] add the packing result: with a fixed beginning-of-sequence token at the first position in pre-training, removing it at inference removes the sink and collapses the validation loss from 2.69 to 7.56, and without it in pre-training the sink forms at the first token anyway, slightly weaker — "attention sinks seem to form always at the first token, regardless of the pre-training packing strategy used". The page reads the resample as removing the original tokens' frequency as well as their identity; no source measures frequency, and none changes it alone while keeping positions.

What is missing for a precise statement is a corpus in which the two forces point at different positions and a measurement of which position wins. On natural corpora the two forces do not point at different positions: the first position of every chunk is both the most visible position — every query reads it — and, in a packed corpus, a position occupied by a boundary token that recurs with high frequency. The question's premise — that visibility and frequency favor different positions — is never exhibited in the sources: the resampling experiments change the tokens at the starts of the chunks and the sink follows them, and no source separates what each change does. A precise statement would fix the corpus (which positions carry which frequencies), the model and the training length, and the criterion by which the sink's position is read — the threshold-based metric of [[gu2025when]], the share of attention on the initial tokens of [[xiao2024efficient]], or the loss.

## What is known

The results below are the ones the wiki holds that bear on the question; none states the question, and none says what decides between visibility and frequency. They are the pieces a solution would be built from.

### The sink exists and its position follows the position, not the content

[[xiao2024efficient]] measured the attention of trained autoregressive language models and found that the majority of layers and heads put a large share of their attention on the initial tokens whatever their content, and that replacing the initial tokens by linebreak tokens still restores the perplexity; their explanation is the visibility argument above.

![[Initial tokens collect a large share of attention regardless of content]]

### The sink forms during training, and its strength grows with context and size

The sink is not present at initialization: in small LLaMA-style models trained from random initialization the run the source plots has the sink metric start to rise between roughly 1,000 and 2,000 optimization steps, and the sink exists on random token sequences and in Pythia-14M.

![[Attention sinks form during pre-training in small autoregressive language models]]

The strength of the sink grows with the training context length, and [[barbero2025why]] predict stronger sinks in larger models and read the LLaMa 3.1 family as showing it; their Figure 5(b) shows the sink developing during training, initially absent, with the rate at which it develops generally increasing with the context length until saturating.

![[Attention sinks grow with training context length and model size]]

### The position of the sink follows the loss function and the data distribution

Three experiments move the sink off the first position by changing what the training data or the loss predict at the starts of the chunks: resampling the first two tokens of the chunks, fixing a token at the second or third position, and prefix language modeling with a prefix longer than one token. The sink moves to the second token under the two-token resample and to the fixed token when it is fixed at the second or third position, and appears among the prefix tokens under prefix language modeling; in the fixed-position experiment the first-position metric falls to 0.00%. The page reads the three as one movement — the sink goes to where the training data places the tokens it treats differently at the starts of the chunks; no paper draws this unification.

![[Resampling the first tokens of chunks moves the attention sink along with them]]

![[Fixing a token in a chunk position moves the attention sink to that position]]

![[Prefix language modeling spreads the attention sink over the prefix tokens]]

### What the sink does once it is there

The wiki also holds what the sink does, which is not its location but its effect: the [[Sink attention bounds the sensitivity of one token to another|over-squashing bound]] of [[barbero2025why]] says that sink attention bounds the sensitivity of one token's representation to another, and removing the sink at inference drops the performance of Gemma 7B, most on the long-context RULER benchmark.

![[Sink attention bounds the sensitivity of one token to another]]

![[Removing attention sinks removes the primacy effect in models trained on long-term recall]]

## What a solution would have to show

A solution would separate the two forces in one training setup and name the winner. Three things have to be true of it.

First, the setup has to make visibility and frequency point at different positions. On a packed corpus with a boundary token at the start of every chunk both forces point at the first position; the corpus that separates them is one in which the most visible position is not the most frequent one — a corpus whose chunks start with a token whose frequency varies, or a corpus whose first position is filled by a rarer token than a later position. No source builds such a corpus: [[gu2025when]]'s resampling changes the token at the starts of the chunks but keeps the positions, and its report that "with more random tokens during pre-training, attention sink tends to disappear" is the closest thing to a frequency experiment the wiki holds, and it does not separate frequency from the loss's prediction pattern.

Second, the sink's position has to be measured during training and not only at the end. [[Attention sinks form during pre-training in small autoregressive language models]] gives the emergence time in one setup, and [[barbero2025why]]'s Figure 5(b) shows the sink developing during training; no source records which position the sink takes while the corpus is varied, and the question asks about the position that becomes the sink "during training", so the answer has to say at which step the choice is made and whether it is stable afterwards.

Third, the statement has to say what decides, in a form that could fail. Either the visible position wins whatever its frequency — in which case the resampling experiments of [[gu2025when]] need another reading, since resampling the first two tokens moved the sink to the second position — or the frequent position wins whatever its visibility, or the two compete and the winner is a function of the corpus statistics, or neither: the sink could sit on a position that is neither visible nor frequent but simply the first position the loss predicts from. The last reading is one [[barbero2025why]]'s packing result bears on: the sink forms at the first token regardless of the packing strategy (the paper states this fact; it does not state that it is a third candidate for the question).

A proof, in the sense of a derivation from the training dynamics, would face the same gap: [[Distinct context tokens gain attention and common tokens lose it]] names which kind of token gains attention in a solved one-layer model — the distinct tokens, by co-occurrence with the query — and the scan-and-snap setting has no positional encoding and no packed corpus, so it does not speak to the visibility of positions; the results in the wiki that connect attention to position are the measurements on trained models, not a derivation from the training dynamics.

## Approaches tried

Three approaches bear on the question, and none of them separates the two forces.

The first varies the data distribution and watches where the sink sits. [[gu2025when]] resample, fix and prefix the tokens at the starts of the chunks and find that the sink follows: it stays on the first position when only the first token is resampled, moves to the second when the first two are resampled or a token is fixed there, and appears among the prefix tokens under prefix language modeling. It went as far as moving the sink to chosen positions; it stopped short of the question because it varies the tokens at the starts of the chunks without measuring frequency, and because the paper reports the tendency that more random tokens make the sink disappear without saying what "more random tokens" means beyond the resampling rules.

The second varies the pre-training strategy and asks whether the first position is special. [[barbero2025why]] pre-train with and without a fixed beginning-of-sequence token and find that the sink forms at the first token regardless of the packing strategy, but that a model trained with the token relies on it at inference; its account is that any token at the first position will do, since the sink's job is to prevent mixing of the tokens after it, and the paper states this as the intuition its packing experiments support.

The third measures the sink's strength and development. [[barbero2025why]] show that the sink grows with the training context length and, across the LLaMa 3.1 family, with the model size; [[gu2025when]] show that the sink metric starts to rise between 1,000 and 2,000 steps in the run they plot and that a smaller learning rate delays it. These are measurements of how strong and when the sink is, and they do not say which position the model chose or why; the position in the default setup of both is the first, because the corpora they train on put boundary or document tokens there.

What none of the three does is train a model on a corpus in which the visible position and the frequent position differ and record which position becomes the sink. That is the experiment the question asks for, and no source reports it.