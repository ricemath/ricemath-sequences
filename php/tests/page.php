<?php

declare(strict_types=1);

// Page: take the example and its output from php/README.md, run the example, compare the output.
// Run: php page.php [scratch-folder]   (the scratch folder default is target/php)

require __DIR__ . '/check.php';

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page has the in-preparation line');

$ok = preg_match('/## Example\s+```php\n(.*?)```\s+Output:\s+```text\n(.*?)```/s', $page, $m) === 1;
check($ok, 'the page has no Example section with a php block and an Output text block');
if (!$ok) {
    finish('page');
}
[$code, $want] = [$m[1], $m[2]];
$folder = $argv[1] ?? $root . '/target/php';
if (!is_dir($folder) && !mkdir($folder, 0777, true)) {
    fwrite(STDERR, "cannot make $folder\n");
    exit(1);
}
$autoload = $root . '/php/src/autoload.php';
$count = 0;
$code = str_replace("require 'vendor/autoload.php';", "require '" . $autoload . "';", $code, $count);
checkSame(1, $count, 'the example loads vendor/autoload.php');
$file = $folder . '/page_example.php';
file_put_contents($file, $code);

$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 ' . escapeshellarg($file) . ' 2>&1';
$got = (string) shell_exec($cmd);
checkSame($want, $got, 'the output of the example');

finish('page');
