---
type: assumption
summary: The GNN variants are trained with Adam at initial learning rate 0.01 and evaluated by 10-fold cross-validation with LIB-SVM, with fixed hyper-parameters for training accuracy.
axis: algorithm
source: "[[xu2018how]]"
locator: "Section 7"
review: draft
---

The GNN variants are trained with Adam with initial learning rate $0.01$, decaying the learning rate by $0.5$ every 50 epochs, and test accuracies come from 10-fold cross-validation with LIB-SVM. For test accuracy the hidden units, batch size, dropout ratio and number of epochs are tuned per dataset. Training accuracies use hyper-parameters fixed across datasets: hidden units of size 64, minibatch of size 128, and dropout ratio $0.5$, with the WL subtree kernel using 4 iterations.

```quote
Following (Yanardag & Vishwanathan, 2015; Niepert et al., 2016), we perform 10-fold cross-validation with LIB-SVM (Chang & Lin, 2011). [...] For all configurations, 5 GNN layers (including the input layer) are applied, and all MLPs have $2$ layers. Batch normalization (Ioffe & Szegedy, 2015) is applied on every hidden layer. We use the Adam optimizer (Kingma & Ba, 2015) with initial learning rate $0.01$ and decay the learning rate by $0.5$ every 50 epochs. [...] We also report the training accuracy of different GNNs, where all the hyper-parameters were fixed across the datasets: 5 GNN layers (including the input layer), hidden units of size 64, minibatch of size 128, and 0.5 dropout ratio.
```
