---
type: concept
summary: "How order information enters, and its effect on what can be expressed and extrapolated."
home: "[[Architectures]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> A transformer has no recurrence and no convolution, so order information has to be injected as a positional encoding, added to the input or applied to the queries and keys inside the attention layers; the encoding decides what the model can express about order, and the sources show how far a model with a given encoding reads beyond the length it was trained at, and what in the encoding decides it.

**Positional encoding** is how a [[Transformers|transformer]] learns the order of its input. [[vaswani2017attention]] introduced the model with no recurrence and no convolution and had to add, in their words, "some information about the relative or absolute position of the tokens in the sequence"; the encoding they chose, the [[Sinusoidal positional encoding|sinusoidal encoding]], is added to the input embeddings at the bottom of the stacks. The encoding is not a detail of one architecture: it is what breaks the permutation equivariance of a bare attention block, and [[yun2020transformers]] show that with trainable positional encodings a constant-width transformer becomes universal on compact domains, where without them it can only represent permutation-equivariant maps. The encoding also shapes how far the model reads sequences longer than the ones it was trained on: the rotary embedding of [[chen2023extending]] writes the attention score as a trigonometric expansion in the relative distance that can fit the trained range and take much larger values beyond it, and the papers that follow — [[liu2023scaling]], which varies the rotary base at fine-tuning, [[xiong2023effective]], which raises the base for the whole of continual pretraining, and [[li2023functional]], which replaces the encoding with a learned relative bias — each measures what happens to extrapolation. This page collects what the sources state about the encoding itself, what it lets a transformer express, and where its extrapolation breaks; the question of length generalization across architectures more broadly is the planned page [[Length generalization]].

## Intuition

A transformer block applies the same function to every position: permute the tokens and the output permutes with them. A sequence model that is to treat two occurrences of a token at two positions differently needs a signal that differs between the two positions, and that signal is the positional encoding. The two classical choices differ in where the signal enters. The sinusoidal encoding is added to the token embedding before the first layer, so the whole stack sees the sum of content and position; the rotary embedding is applied inside every attention layer to the queries and keys only, rotating each pair of coordinates by an angle proportional to the position, so that the dot product of an encoded query and an encoded key depends on the positions only through their difference.

Two properties the page's sources bear on follow from what the attention layer computes; the pairing itself is the page's, and the individual facts are each cited below. The first is *relative*: the score between a query and a key should depend on how far apart the two are, not on where they sit. The rotary score has this property exactly, as the expansion below shows; for the sinusoidal encoding the fixed-offset linear map was [[vaswani2017attention]]'s stated hypothesis for choosing it — "for any fixed offset $k$, `PE_{pos+k}` can be represented as a linear function of `PE_{pos}`" — and the paper does not prove it. The second is *range*: the model is trained on sequences of a fixed length $n_{\text{train}}$, so the encoding is only ever evaluated at positions up to $n_{\text{train}}$, and beyond that length the model reads values of the sine and cosine it has never been trained on. [[liu2023scaling]] count how many rotary angles complete a whole period within the training length and find that the rest — the dimensions whose period is longer than the training length — are what breaks extrapolation; [[xiong2023effective]] find that a model with the rotary encoding untouched cannot attend beyond about 4000 to 6000 tokens even after long-context continual pretraining, and raise the base to fix it.

## The smallest model that shows it

The smallest setting in which the rotary encoding is exact is one attention head of one layer. Let the head have dimension $d_{\text{head}}$, let a query $\mathbf{q}$ sit at position $\mathrm{pos}_{\mathrm{q}}$ and a key $\mathbf{k}$ at position $\mathrm{pos}_{\mathrm{k}}$, and let both be encoded by the [[Rotary position embedding|rotary position embedding]] with a fixed rotary base. The attention score is then

$$a(s) = \mathrm{Re}\left[\sum_{t=0}^{d_{\text{head}}/2-1} h_t\,\mathrm{e}^{\mathrm{i} s\, \omega_t}\right], \qquad s = \mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}},$$

a weighted sum of $d_{\text{head}}/2$ complex exponentials in the relative distance, with weights $h_t$ built from the query and the key. Every property of the encoding reads off this formula: the score depends on the positions only through $s$, so the encoding is relative; the basis functions are fixed once the base is fixed, so the score is a function from a finite-dimensional family; and, with a head dimension large enough, the family is a universal approximator that can fit any function on $[0, n_{\text{train}}]$ while taking much larger values beyond it, which [[chen2023extending]] give as the mechanism of the extrapolation failure, as an observation illustrated by their Figure 2 rather than a theorem. The statement note below gives the expansion as [[chen2023extending]] state it.

## Formal statement

The encoding itself is defined in its own note, with the passage of [[chen2023extending]] in which the definition is stated.

![[Rotary position embedding]]

The absolute encoding of the original transformer is defined in its own note, from [[vaswani2017attention]].

![[Sinusoidal positional encoding]]

What the rotary score is, as a function of the relative distance:

![[A rotary encoder's attention score is a trigonometric expansion]]

What the encoding buys in expressive power, for the absolute case with trainable encodings, from [[yun2020transformers]]:

![[Trainable positional encodings make a constant-width transformer universal on compact domains]]

What happens to extrapolation when the one condition of the encoding that the sources vary — the rotary base — is changed, from [[liu2023scaling]]:

![[Fine-tuning a rotary model with a larger rotary base raises the length at which its perplexity rises]]

The two conditions the statements above hold under, the fixed rotary base and the fixed training context window, are assumptions of their own:

![[Rotary position encoding with a fixed rotary base]]

![[Pretrained on a context window of a fixed length]]

## Evidence and limits

- **What is measured.** The extrapolation numbers are perplexity and retrieval probes on language models trained on text: [[chen2023extending]] on LLaMA 7B to 65B extended from 2048 to 32768 tokens, [[liu2023scaling]] on LLaMA2 7B and 13B fine-tuned at 4K and read out beyond 100K, and on a 7B model fine-tuned at 16K and read out to 1M, its 70B run validating the bound at 32K, [[xiong2023effective]] on Llama 2 checkpoints continually pretrained to 32768 tokens, and [[li2023functional]] on 125M and 350M decoder-only models pretrained on C4 at 2048 tokens and evaluated to 8192. The expressivity result of [[yun2020transformers]] is a theorem about a constructed network, not a measurement.
- **What is proved and what is observed.** The trigonometric expansion is an identity, proved by substitution. The bound of [[liu2023scaling]] is a formula the paper states without a proof, for the length at which perplexity is predicted to turn; the paper compares it with the measured turning points and calls the agreement remarkable, and its account of why the dimensions beyond the critical dimension break extrapolation rests on the periodicity argument of its Sections 3.2 and 3.3, while its three interventions — capping the position indices of the last dimensions, Dynamic NTK at inference, and removing those dimensions and fine-tuning — it offers as compelling evidence for the correlation between the critical dimension, the attention-score shifts and the extrapolation upper bound. The observation that the trigonometric family can fit the trained range and take much larger values beyond it is illustrated by fitted curves, not proved for every trained model.
- **The papers change different things.** [[liu2023scaling]] vary the rotary base at fine-tuning, [[xiong2023effective]] raise it for the whole of continual pretraining together with the data and the sequence length, [[chen2023extending]] scale the position indices instead, and [[li2023functional]] replaces the encoding with a learned relative bias; the page does not combine their numbers into one ranking, because what each changes is not the same.
- **The original rotary paper is not cited.** The definition of the rotary embedding and the fixed base are quoted from [[chen2023extending]], which describes the encoding as the one LLaMA uses and cites Su et al. (2021); the arXiv record of that paper could not be opened, so the wiki cites the secondary source (see the pull request description).
- **What the encoding does inside a trained model is not known.** The statements above say what the encoding computes and how far a model reads beyond its training length; none says what the model learns from the encoding, and [[engels2024not]] find that some of what a language model represents about order — circular features of days and months — lives in the hidden states rather than in the input encoding.

## Relation to other ideas

- **[[Transformers]]** is the architecture the encoding serves: the encoder and decoder stacks of [[vaswani2017attention]] take the encoding as input, and every statement above is about the attention layers inside them.
- **[[Attention mechanism]]** is the layer the encoding acts on: the rotary embedding changes the scores of [[Scaled dot-product attention]], and the learned relative bias of [[li2023functional]]'s FIRE is added to them.
- **[[Expressivity of transformers]]** is the page the universality result belongs to: [[Trainable positional encodings make a constant-width transformer universal on compact domains]] is stated there, and this page collects what the encoding itself is and what it costs in extrapolation.
- **[[Length generalization]]**, planned on the Architectures hub, is the broader question — when a sequence model trained on short inputs extrapolates to longer ones — of which the extrapolation statements above are the rotary-encoding part.
- **[[In-context learning]]** is the ability a trained transformer shows on prompts that hold examples; the position of an example in the prompt is part of what the model reads, and the encoding decides how it tells the examples apart.