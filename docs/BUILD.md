# Сборка и публикация Cloud Radio

[Вернуться к README](../README.md)

## Сборка на Windows

1. Установи [Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/) с компонентом «Разработка классических приложений на C++», MSVC x64 и Windows SDK.
2. Установи [Rustup](https://rustup.rs/) для MSVC x64 и [.NET 8 SDK x64](https://dotnet.microsoft.com/download/dotnet/8.0). Rustup выберет компилятор из `asi/rust-toolchain.toml`. [Node.js](https://nodejs.org/) 22 или новее нужен для тестов плеера. Без него сценарий пропустит эти тесты.
3. Открой папку с `Build.cmd` и запусти его двойным щелчком или командой из PowerShell. При первой сборке потребуются загрузки из Rustup, crates.io и NuGet.

   ```powershell
   .\Build.cmd
   ```

4. После строки **Build complete** в `dist` будут ASI, автономный Windows-плеер, конфиг и `SHA256SUMS.txt`. Для запуска плеера понадобится WebView2 Runtime. Если сборка остановилась, найди первую ошибку в выводе. Если от предыдущей попытки остался `dist`, перемести его перед повторной сборкой.

Тесты с реальным DualSense и с образом игры помечены как `ignored`. Обычная сборка запускает остальные тесты Rust. Папка `dist` появляется только после запуска публикации плеера. Используй её для установки после успешного завершения сценария.

## Первый коммит на GitHub

Распакуй архив исходников в отдельную папку. В корне должны быть видны `README.md`, `Build.cmd`, `asi/`, `player/` и скрытая папка `.github/`. Создай пустой репозиторий на GitHub. Из корня распакованного архива выполни команды, подставив свои `OWNER` и `REPO`.

```bash
git init -b main
git add .
git diff --cached --stat
git commit -m "Import Cloud Radio v0.1.4"
git remote add origin https://github.com/OWNER/REPO.git
git push -u origin main
```

Перед коммитом проверь индекс. Там должны быть код и документация. Профиль WebView2, секретные ссылки, журналы, `dist` и файлы игры оставь вне репозитория.

## Сборка через GitHub Actions

1. После отправки исходников на основную ветку открой **Actions → Build Cloud Radio → Run workflow**.
2. После успешного запуска скачай **CloudRadio-win-x64** из раздела **Artifacts** выбранного запуска. Это пакет для установки из [README](../README.md#установка).
3. Для публичной публикации создай черновик в **Releases → Draft a new release**, укажи тег, например `v0.1.4`, и приложи ZIP с содержимым `dist`. Дай архиву понятное имя, например `CloudRadio-v0.1.4-win-x64.zip`. Укажи в описании совместимый билд игры, изменения и то, что удалось проверить.

Задание запускается вручную и сохраняет артефакт сборки на 7 дней. Оно не создаёт публичный релиз и не требует секретов SoundCloud. [Документация GitHub о ручном запуске workflow](https://docs.github.com/actions/managing-workflow-runs/manually-running-a-workflow).

Перед публикацией проверь архив на чистой установке. Должны открываться мини-плеер и обычный публичный трек. Затем проверь звук станции, Page Down и Page Up, смену станции и появление обложки в игре. Если какие-то проверки не проводились, укажи это в примечаниях к релизу.

## Своя иконка

Возьми квадратный PNG с прозрачным фоном. Если установлен Python с Pillow, следующая команда сформирует `cloud_rgba.bin` из файла `my-icon.png`.

```powershell
py -c "from PIL import Image; from pathlib import Path; img=Image.open('my-icon.png').convert('RGBA').resize((256,256), Image.Resampling.LANCZOS); Path('cloud_rgba.bin').write_bytes(img.tobytes())"
```

Проверь, что файл занимает ровно **262 144 байта**. Скопируй его рядом с ASI и поставь в конфиге `custom_icon = true`. Для постоянной иконки без обложек поставь `album_art = false`. После замены перезапусти игру. Удали `cloud_rgba.bin`, чтобы снова использовать встроенную иконку.

## Устройство проекта

| Путь | Назначение |
| --- | --- |
| `asi/src/lib.rs`, `setup.rs` | Определение сборки игры и настройка станции. |
| `asi/src/link.rs`, `pad.rs` | Запуск плеера, обмен командами через локальные потоки, клавиатура и геймпад. |
| `asi/src/beat.rs`, `inject.rs` | Захват звука процесса WebView2 через WASAPI и передача в игровой микшер. |
| `asi/src/icon.rs`, `art.rs` | Иконка станции и данные обложек. |
| `player/Program.cs`, `player/www/` | Windows-плеер, трей, виджет SoundCloud, локальный профиль. |
| `tests/player.cjs` | Автономные тесты на имитации виджета. |

Тесты плеера можно отдельно запустить из корня:

```bash
node --test tests/player.cjs
```
