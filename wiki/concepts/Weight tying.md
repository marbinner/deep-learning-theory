---
type: concept
summary: "Sharing the input embedding of a language model with its output layer, and what the sharing changes in training and in the learned embeddings."
home: "[[Architectures]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A language model may read a token in and score it with the same matrix: tying the input embedding to the output classifier removes a matrix from the parameter count of a model with a large vocabulary, and it changes what training does to that matrix, since every row is then updated at every step and the row of a word that never occurs diverges when the convex hull of the hidden states of its corpus does not contain the origin.

**Weight tying** is the practice of setting the matrix that turns a token into the vector the network reads equal to the matrix that turns the network's state into a score for every token, as one matrix $\mathbf{Em}$ with the score of a token from the state the output layer reads equal to the inner product of its row of that matrix with the state. It matters for two reasons that the sources treat separately. The first is size: tying removes a matrix from the count. [[press2017using]] measure what it removes at about 28 per cent and 52 per cent of the parameters in attention-based translation, and in the recurrent language models they also train at 15M, 8M and 2M parameters, from 66M to 51M, from 32M to 24M and from 4.65M to 2.65M, while the test perplexity falls. The second is what the sharing does to the representation: the same vector is read in as the input of the model and scored against at the output, which [[gao2019representation]] calls the input of the first layer and the weight of the last. In that setting [[gao2019representation]] find that the word vectors lie in a narrow cone with almost all pairwise cosines positive, and prove that the row of a word that occurs in no sample diverges when the convex hull of the hidden states does not contain the origin. The page collects what is measured about both: the definition of the tying, the update rule it changes, the perplexity and parameter results, and the geometry the tied matrix takes.

## Intuition

A language model has two ends. At the input end, a token is looked up in a matrix and its row is what the network reads; at the output end, the state the network has built is compared against a matrix, one row per token, and the inner product with each row is that token's score. The two matrices are expected to hold similar things for different reasons: of the input matrix, that rows of similar words make the network react similarly, and of the output matrix, that rows of interchangeable words get similar scores ([[press2017using]]). A model whose read-out state has the same width as its embedding can be built with one matrix instead of two, which is what [[press2017using]] do: for the models they study the input matrix and the output matrix are of exactly the same size.

What tying then does is make the two roles of a vector the same vector. Two things follow, and the sources measure both. The first is that the vector is trained from both ends at once: in an untied model the row of the input embedding of a rare word is updated only a small number of times, at the steps where the word is the input, while the output embedding updates every row at every step, so the tied matrix inherits the frequent updates of the output role — [[press2017using]] show that the tied embedding of a trained language model is more similar to the untied model's output embedding than to its input one. The second is what the sharing asks of one matrix. [[press2017using]] state that the tied embedding "evolves in a more similar way to the output embedding", and [[gao2019representation]] find in a trained generation model that the tied vectors of a transformer lie in a narrow cone with almost all pairwise cosines positive; the same paper explains the clustering by the optimization of low-frequency words, whose hidden states vary widely. [[pappas2018beyond]] draw the other consequence of the equality: it gives every word with a similar input embedding a similar chance of being generated.

## The smallest model that shows it

The smallest setting in which the tying can be seen is the one [[press2017using]] analyse: a language model with an input embedding, two recurrent layers and a softmax output, trained by stochastic gradient descent, at one timestep with the input word and the target word distinct. Writing the gradient of the loss with respect to each row of the two matrices shows that in the untied model only one row of the input embedding moves, the row of the current input word, while every row of the output embedding moves; in the tied model every row moves, and for all but one of them the move is the move the output embedding made. The argument is one step long and reads off which rows have a nonzero gradient, and the source checks it against trained models by correlating the cosine distances between all pairs of words.

The next smallest setting is the one [[inan2017tying]] analyse: the same kind of model, with an extra term in the loss that scores the prediction against a target built from the embedding space. At a temperature that tends to infinity, with zero training loss, a zero output bias, both matrices of full rank and more linearly independent hidden states than the width, the gradient of that term drives the output matrix into the column space of the transposed input embedding, which is the tying up to a linear map. The measurement of the source agrees: with the augmented loss alone at temperature $10$ the distance between the two subspaces falls from almost $1$ to about $0.06$. Here the tying is not imposed but derived, as the loss the model minimises points at it.

## Formal statement

The definition of the tying, and of the untied model it is imposed on:

![[Embedding tying]]

The condition it imposes on a model, as the architecture-side assumption the results below are stated under:

![[Input embedding tied to the output classifier]]

The two results that describe what the tying changes about training. The first is about the update rule:

![[Tying the two embeddings gives every row of the embedding an update at every step]]

The second is about the loss the tying imitates:

![[A loss on the embedding space drives the output matrix into the span of the input embedding]]

The three empirical results, all about models whose two ends are tied:

![[Tying the input and output embeddings lowers the perplexity of recurrent language models]]

![[Tying the output embedding to the input embedding of an attention-based translation model halves the parameters at equal quality]]

![[The tied embedding of a generation model lies in a narrow cone]]

And the one exact statement about the tied matrix, which is a statement about the row of a word that never occurs:

![[The row of a word that does not occur in a tied model diverges]]

## Evidence and limits

The evidence is six papers, and each of them compares less than the page needs. [[press2017using]] is the source of the recommendation and of the parameter and perplexity numbers: it ties and unties within three model families, and reports a perplexity gain on the Penn Treebank in two LSTM configurations and a recurrent highway network, a saving of about 28 and 52 per cent of the parameters in attention-based translation at close to the baseline BLEU, and one negative result, that in the word2vec skip-gram model the tied embedding is the weakest of the three embeddings on all five similarity benchmarks. Its translation results are two language pairs at one configuration, and the differences in BLEU go in both directions, by a few tenths of a point; the paper reports one BLEU per model and no variation across runs.

[[inan2017tying]] supplies the theory, and it is a limit theory: infinite temperature, zero training loss, zero output bias, and the input embedding and the hidden state of the same width, a scenario the paper itself says is hard to replicate. Its measurement trains with the augmented loss alone, without regularization and with every row of the input embedding of norm one, which is not the setup of its perplexity results. [[gao2019representation]] measures the geometry of the tied matrix on one transformer, read through a rank-2 projection, and says the observations are similar in an LSTM model without showing that projection; it reports no untied comparison, so the narrow cone is an observation about tied models and not a measurement of what tying costs. Its theorems are about a word that occurs in no sentence, which a trained model does not have, and the extension to rare words is a bound whose constant depends on a bound on the other piece of the loss. [[pappas2018beyond]] lists three limits of tying — similar input embeddings get similar generation chances, the relation between outputs is captured only implicitly, and the context dimension is forced to equal the embedding dimension — and argues them from the parametrization without measuring them; its own tied-versus-untied comparison over the two language pairs English-German and English-Finnish in both directions has the tied model significantly lower on two of the four sets. [[dehghani2019universal]] and [[gu2018non]] are on the page for what each does share: the first ties the parameters of one block across all its layers, the second shares the source and target embeddings of its WMT datasets over one byte-pair encoding vocabulary. Neither measures what the sharing changes.

No note on this page states a theorem about the function of a trained model: the two proved statements are about the optimum of one row with the other parameters fixed ([[The row of a word that does not occur in a tied model diverges]]) and about a limit in which the training loss is zero ([[A loss on the embedding space drives the output matrix into the span of the input embedding]]). No note measures the tied and the untied model at a matched parameter count; the tied models of [[Tying the input and output embeddings lowers the perplexity of recurrent language models]] are the smaller ones.

The page shows no figure: `cargo run -- figures` lists none that draws an embedding matrix and the matrix it is tied to, and the statements above are a definition, an update-rule reading, corpus measurements and two theorems about a matrix.

## Relation to other ideas

- [[Looped transformers]] and [[Deep equilibrium models]] are the other tying in this wiki, and it is across depth rather than across the two ends: there the same block of layers is applied many times, here the same matrix serves the input and the output. The two are independent, and a model can do either or both.
- [[Softmax language model]] is the form of the output that both settings take, and it defines the two vectors whose spaces are kept separate there; tying is exactly the choice to identify them.
- [[Logit lens and tuned lens]] reads a model's hidden state through the output matrix, so what that matrix is shapes what the lens shows: in a tied model, by the definition of the tying and not by any measurement on this page, the lens scores the state against the same vectors the model reads its tokens with.
- [[Linear representation hypothesis]] is the question the geometry of the tied matrix bears on: if a direction stands for a feature, then the tied matrix has to serve both as a repository of such directions and as the classifier that reads them out.
- [[Attention mechanism]] and the transformer architecture are where the trick is used, but the papers on this page measure it in recurrent models and in attention-based encoder-decoders. [[dehghani2019universal]] ties the parameters of one block across all its layers, which is a tying across depth, and [[gu2018non]] shares the source and target embeddings of its WMT datasets over one byte-pair encoding vocabulary. Neither of the two measures what its sharing changes.