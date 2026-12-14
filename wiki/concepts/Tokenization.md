---
type: concept
summary: "What theory says about splitting text into tokens, and how the choice of tokens changes what a language model can learn and how fast."
home: "[[Scale and emergence]]"
prerequisites: ["[[Cross-entropy loss]]", "[[Next-token prediction]]", "[[Compression bounds]]", "[[Masked language modelling]]", "[[Tokenizer (definition)]]", "[[Unigram model over tokens]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!notation]
> - $T$ — the length of a sequence of characters or tokens; the notes this page embeds declare $T$ for the sequence the loss is measured on and for the length of a sequence in the masked language modelling objective, which is the same quantity here.

> [!claim]
> Tokenization decides what a language model's input is made of, and on Markov sources it decides how close the simplest model can come: on characters every unigram model is forced to pay the entropy of the stationary distribution per position, while a dictionary of the right size makes the best unigram model over tokens nearly optimal — and compression algorithms such as LZW and a sequential BPE find such dictionaries without ever fitting one.

**Tokenization** is the split of a string of characters into the tokens a language model reads: a dictionary of tokens, and the rule that encodes a string as a sequence of them and decodes it back. Every language model trained on text is trained through a tokenizer, and the tokenizer is chosen before training and rarely examined after: a large proportion of open-source and commercial LLMs use BPE as the tokenization algorithm of choice ([[rajaraman2024analysis]], Section 4.3); the tokenizer is adapted on a portion of the training data and frozen before the model is trained (Section 1). The theory of what the choice does to learning is young and tractable where the data is simple. On Markov sources over characters, [[rajaraman2024analysis]] proves that on characters every unigram model pays at least the entropy of the stationary distribution per position — a gap that is unbounded for chains that switch rarely — while with a dictionary of the right size the best unigram model over tokens is nearly optimal, and that two compression algorithms find such dictionaries. On the training side, [[zouhar2023formal]] proves that the greedy algorithm of BPE approximates the best merge sequence within a constant factor, and [[bostrom2020byte]] measures empirically that the tokenization changes how well the pretrained model does downstream. This page states what is known in each of these settings and where the knowledge stops.

## Intuition

A next-token predictor trained on characters of a Markov source faces a source whose next character depends on the current one. A model that uses no context — a [[Unigram model over tokens|unigram model]] — assigns every character a fixed probability: on any ergodic source every member of the family loses at least the entropy of the stationary distribution per position (Theorem 2.1), and for the character tokenizer the optimal member is the stationary distribution itself (Section A.4). The source of [[rajaraman2024analysis]] shows that this is a property of the family of models — the bound holds for every unigram model — and that the gap is unbounded on chains that switch rarely between long runs.

Tokenization changes the family. The source's key insight is that a tokenizer which allocates tokens to substrings that appear next to each other frequently makes the i.i.d. model over tokens a better approximation of the source, because the dependencies of the source live inside the tokens and the predictor only has to assign the tokens their frequencies (Section 4, "Key insight"). The cost is the dictionary: the toy tokenizer of all substrings of a fixed length needs $\exp\bigl(\frac{1}{\delta}\log(1/\delta)\bigr)$ tokens to reach a factor $2$ of optimal, while the dictionaries of Theorem 4.1 reach the same factor with about $1/\delta^2$ tokens, where $\delta$ is the smallest transition probability.

The two papers of the training side look at the same object from the other end. BPE builds its dictionary by merging the most frequent pair of symbols over and over, which is what its greedy rule does in practice; [[zouhar2023formal]] shows this greedy procedure is never arbitrarily suboptimal — it approximates the best merge sequence of the same length within a constant factor set by the total backward curvature of the compression utility. [[bostrom2020byte]] compares two tokenization algorithms end to end on pretrained masked language models and finds that the one which aligns its tokens with morphology, unigram LM tokenization, matches or beats BPE on every downstream task it tries — evidence that the choice of tokens carries inductive bias into what the pretrained model learns.

## The smallest model that shows it

The smallest setting in which the effect is visible is a Markov source over two characters, the switching chain of [[rajaraman2024analysis]]: the chain flips its state from $0$ with probability $1-\delta$ and from $1$ with the same probability, so for small $\delta$ it produces long runs of $0$s and $1$s that rarely switch. The source's Example 2.2 takes this chain: its entropy rate tends to the binary entropy of $\delta$ per character while the stationary distribution stays uniform, so the ratio of the unigram lower bound $T\log 2$ to the entropy rate goes to infinity as $\delta \to 0$ ([[A unigram model over characters pays the entropy of the stationary distribution per position]]). The experiment the source runs on this chain makes the same point about a trained transformer, at the order-2 switching chain with switching probabilities $0.8$: a character-level transformer does not improve its test loss beyond the best unigram model on the training data within the training budget (Figure 2(a)), while a transformer trained on the output of a BPE tokenizer with a dictionary of $10$ tokens reaches the optimal bound (Figure 2(b)); the tokenized models have up to $70\times$ fewer parameters than the character-level ones (Figure 2 of the source, reported in [[rajaraman2024analysis]]).

The training side has its own smallest setting: one string over a small alphabet. The greedy BPE of [[zouhar2023formal]] is measured against the best merge sequence of the same length on that string, and the ratio of their compression utilities is bounded below by a constant that does not depend on the length of the string ([[Greedy BPE approximates the best merge sequence within a constant factor]]).

## Formal statement

The gap that tokenization has to close, on any ergodic character source:

![[A unigram model over characters pays the entropy of the stationary distribution per position]]

The positive half: with a dictionary of the right size, the best unigram model over tokens is nearly optimal, and the dictionary can be learnt from a dataset of nearly that many characters:

![[A dictionary of D tokens makes the best unigram model near-optimal on a Markov source]]

Two algorithms attain this bound. LZW, which makes the shortest unseen prefix of the training string the next token, attains the same guarantee:

![[The LZW tokenizer attains the near-optimal unigram bound on Markov sources]]

A sequential, sample-splitting variant of BPE attains it up to a factor of $2$, on a dataset of about the square of the dictionary size:

![[Sequential BPE attains the unigram bound up to a factor of two]]

The conjecture that removes the assumption on the transitions:

![[The near-optimal unigram guarantee may hold for every Markov chain]]

On the training side, the greedy algorithm of BPE approximates the best merge sequence within a constant factor:

![[Greedy BPE approximates the best merge sequence within a constant factor]]

And the empirical comparison of two tokenization algorithms on pretrained masked language models:

![[Unigram-LM tokenization aligns better with morphology than BPE]]

![[Unigram-LM tokenization matches or beats BPE in fine-tuned downstream tasks]]

The objects the statements are made of are defined here:

![[Tokenizer (definition)]]

![[Unigram model over tokens]]

The conditions the statements hold under:

![[A fixed ergodic Markov source with all transitions bounded away from zero]]

![[BPE training on a single string]]

## Evidence and limits

The theorems are about unigram likelihood models over tokens trained optimally, with the cross-entropy measured on fresh sequences from the source; they say nothing about a transformer trained by gradient descent, and the source states this itself: its finite-sample results concern a different estimator of the optimal unigram model, and the learning trajectory of transformers is left to future research (Section 5.1 of [[rajaraman2024analysis]]). The positive results assume every transition of the source has probability at least $\delta$; dropping the assumption is the conjecture above. The data is a Markov source over characters, not natural text, and the interaction between the dictionary and the encoder is studied only in appendices.

The guarantee of [[Greedy BPE approximates the best merge sequence within a constant factor]] is about the compression utility of the training string — the characters the merge sequence removes from it — and not about any loss on fresh data; the total backward curvature has no formal bound, and the constants $0.37$ and $0.43$ are estimates from enumeration over strings of length at most $15$ and merge sequences of length at most $4$, not theorems.

The empirical findings of [[bostrom2020byte]] are for one architecture family at one scale: RoBERTa-base on Wikipedia-scale corpora in English and Japanese, at one vocabulary size of 20,000 tokens, with each model pretrained once per tokenization, so the seed variation covers fine-tuning only. The morphology comparison measures agreement with reference segmentations, not the effect of that agreement on task performance; the paper suggests that the higher morphological plausibility of the unigram LM tokenization may translate into better downstream performance, and the link between the two is its interpretation (Section 4). The paper separately reports that BPE's greedy construction leaves intermediate junk tokens and absorbs frequent affixes, while the unigram LM method selects tokens by a global optimization (Section 3.2). The source also reports that standard BPE can fail on a pathological training dataset drawn from a stochastic source ([[rajaraman2024analysis]], Eq. (14) and Table 1), so a guarantee for the standard algorithm would require arguing that such datasets are unlikely.

## Relation to other ideas

Tokenization is the input half of [[Next-token prediction]]: the objective the model is trained with is the cross-entropy of the encoded sequence, and the tokenizer and the likelihood model are designed together, which the source of [[rajaraman2024analysis]] calls a chicken-and-egg problem (Section 2); in practice the tokenizer is adapted on a portion of the training data and frozen before the model is trained (Section 1 of the same source). The lower bound on this page is stated on one fixed Markov source over characters, the data condition of [[A fixed ergodic Markov source with all transitions bounded away from zero]]; the per-sequence-chain setting of [[Markov chain sequence data (definition)]] is a different data model, as that assumption note says.

The compression view of the dictionary is the view [[Compression bounds]] takes of the model only in the word "compression": a tokenizer that assigns tokens to frequent patterns is a compressor of the training string, and [[The LZW tokenizer attains the near-optimal unigram bound on Markov sources]] is a statement that a compression algorithm, run once on the data, produces a dictionary that makes the simplest likelihood family nearly optimal. What the two share is that a description in few characters carries most of the structure; whether compression of the data and compression of the model are the same thing is not asked by any of the sources cited here.
