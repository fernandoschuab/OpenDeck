# Investigação

`input_simulation.rs` já recebe RON e opera sobre `enigo::agent::Token`. O enum cobre texto, tecla, código físico, botão, movimento, rolagem normal e suave, posição e tamanho de tela. O contrato `sendToPlugin` já encaminha JSON com contexto de instância. A alternativa de interpretar RON no JavaScript foi descartada para preservar aliases, escapes, defaults e sintaxe legada.
