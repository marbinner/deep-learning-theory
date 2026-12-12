---
type: paper
title: "Aligning Books and Movies: Towards Story-like Visual Explanations by Watching Movies and Reading Books"
authors: [Yukun Zhu, Ryan Kiros, Richard Zemel, Ruslan Salakhutdinov, Raquel Urtasun, Antonio Torralba, Sanja Fidler]
year: 2015
venue: "2015 IEEE International Conference on Computer Vision (ICCV)"
arxiv: "1506.06724"
doi: 10.1109/ICCV.2015.11
summary: Introduces the BookCorpus, a collection of 11,038 free books written by unpublished authors, and trains a sentence embedding on it to align books with their movie releases.
review: draft
---

## What it shows

- Collects the BookCorpus, 11,038 free books written by yet unpublished authors and downloaded from the web, each of more than 20K words to filter out noisier shorter stories, with books in 16 genres such as Romance (2,865 books), Fantasy (1,479), Science fiction (786) and Teen (430) (Section 3, Table 2).
- Reports the summary statistics of the corpus in Table 2: 11,038 books, 74,004,228 sentences, 984,846,357 words, 1,316,420 unique words, a mean of 13 and a median of 11 words per sentence.
- Trains a sentence-embedding model on the corpus: given a tuple of consecutive sentences, an encoder RNN encodes the middle sentence and two decoder RNNs reconstruct the previous and the next sentence, with the objective of the sum of the log-probabilities of the words of the two neighbours conditioned on the encoded sentence (Section 4.1).
- Builds the MovieBook dataset, 11 movie/book pairs annotated by hand with 2,070 correspondences between shots of the movie and sentences of the book, on which the alignment model is evaluated (Section 3, Table 1).

## Limits

The paper is a vision-and-language paper: its quantitative results measure the alignment of movies with books (recall and average precision under the paper's thresholds), and the sentence embedding is evaluated qualitatively, by nearest neighbours of query sentences. The corpus was collected from the web; the paper itself does not state a licence for it. The summary statistics of Table 2 are reported for the corpus as collected, and the paper does not say how the sentence embedding's performance depends on the corpus size.
