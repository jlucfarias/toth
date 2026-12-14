# Changelog

Todas as principais alterações serão documentadas neste arquivo.

O formato é baseado no [Keep a Changelog],
e este projeto segue o versionamento semântico ([SemVer]).

## [Não lançado]

### Adicionado

- Criando página de prefácio utilizando arquivo de modelo.

## [0.3.0] - 2026-12-07

### Adicionado

- Permitir utilizar um nome personalizado para a página de título (`<title>`).
- Permitir utilizar um caminho personalizado para a página de título no epub.
- Adicionando Justfile.
- Adicionando arquivo `rustfmt.toml` e reformatando arquivos.

### Alterado

- Melhorando o tratamento de erros e as mensagens

## [0.2.0] - 2026-11-20

### Adicionado

- Exportando livro como epub e criando arquivo no sistema de arquivos.
- Importando metadados do arquivo `.toml` para o epub.
- Importando imagem de capa do arquivo `.toml` para o epub.
- Criando página de título utilizando arquivo de modelo.
- Permitir ignorar criação da página de título na exportação de epub.
- Permitir utilizar um modelo personalizado de página de título na exportação de epub.

## [0.1.0] - 2026-10-16

### Adicionado

- Novo parâmetro de formato com `epub` como valor padrão.
- Novo parâmetro de caminho de saída usando o parâmetro `book_path` como valor padrão.

### Alterado

- Dividir em dois pacotes: core e cli.

## [0.0.1] - 2026-10-03

### Adicionado

- Início do projeto com estrutura básica de CLI.
- Mostrar título do livro a partir do arquivo `book.toml`.

[Keep a Changelog]: https://keepachangelog.com/pt-BR/0.3.0/
[SemVer]: https://semver.org/spec/v2.0.0.html
[0.2.0]: https://github.com/jlucfarias/toth/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/jlucfarias/toth/compare/v0.0.1...v0.1.0
[0.0.1]: https://github.com/jlucfarias/toth/releases/tag/v0.0.1
