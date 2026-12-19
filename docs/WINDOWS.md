# Rustfiles para Windows x64

Versão experimental sem assinatura digital. Extraia o ZIP e abra rustfiles.exe em uma conta comum. Use uma pasta de teste com cópias de arquivos. A interface usa Direct3D 11. O pacote contém os shaders compilados do GPUI.

## Roteiro de teste

1. Abra uma pasta com nomes acentuados e alterne entre lista e grade com Ctrl+1 e Ctrl+2.
2. Selecione uma imagem e pressione Espaço. Teste o zoom, arraste e feche com Esc.
3. Crie uma pasta, copie um arquivo para ela e repita a cópia para testar o conflito.
4. Envie uma cópia para a lixeira e restaure pelo Rustfiles. A lixeira é interna e fica em %LOCALAPPDATA%\rustfiles\Trash. O histórico e as preferências também ficam no perfil do usuário.
5. Feche a janela e abra novamente para testar a restauração da sessão.

## Limites desta versão

O clipboard de arquivos é interno. Para mover entre unidades, use cópia e verifique o destino. A cópia não segue junções ou links e não preserva fluxos NTFS alternativos, ACLs ou todos os metadados. O monitoramento usa datas das pastas. F5 atualiza a listagem. As ferramentas opcionais ffmpeg, ffprobe, ffplay, pdftoppm e pdfinfo precisam estar no PATH para as respectivas prévias.

Use Get-FileHash .\rustfiles.exe no PowerShell para comparar com SHA256SUMS.txt. O hash permite verificar a integridade e não substitui uma assinatura.
