self:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.sapa;
  json = pkgs.formats.json { };
  # paths.rs: ProjectDirs::from("me", "paolino", "sapa").
  configDir =
    if pkgs.stdenv.hostPlatform.isDarwin then
      "${config.home.homeDirectory}/Library/Application Support/me.paolino.sapa"
    else
      "${config.xdg.configHome}/sapa";
  declared = json.generate "sapa-settings.json" cfg.settings;
  jq = lib.getExe pkgs.jq;
  readSecret = key: path: ''
    if [[ -r ${lib.escapeShellArg path} ]]; then
      sapaSecrets+=(--rawfile ${lib.escapeShellArg key} ${lib.escapeShellArg path})
    else
      warnEcho ${lib.escapeShellArg "Sapa: cannot read ${path}, keeping the current ${key}"}
    fi
  '';
in
{
  options.programs.sapa = {
    enable = lib.mkEnableOption "Sapa, a native WhatsApp client";

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      defaultText = lib.literalExpression "sapa.packages.\${pkgs.stdenv.hostPlatform.system}.default";
      description = "The Sapa package to install.";
    };

    settings = lib.mkOption {
      type = lib.types.attrsOf json.type;
      default = { };
      example = lib.literalExpression ''
        {
          check_for_updates = false;
          message_sound = "none";
          theme = "dark";
          custom_theme = null;
        }
      '';
      description = ''
        Keys merged into Sapa's `settings.json` on every activation. Keys
        left out keep whatever the app last saved, so window geometry, recent
        emoji and the lock verifiers survive. A key declared here is reset on
        the next activation if it is changed in the app. Per-account preferences
        such as read receipts live in each account's own file and cannot be
        declared here. Each linked number keeps its own theme: a declared
        `theme` or `custom_theme` that differs from the one Sapa last saved
        becomes the theme of the number on screen when Sapa next starts. A local palette wins over `theme`, so declare
        a built-in theme with `custom_theme = null`, and `theme = "system"`
        with `messages_theme = false` so a saved Messages choice does not come
        back. Restart Sapa after
        activation: it reads the file at start, and its next save writes back
        the values it holds in memory.

        Values are copied to the Nix store, which every local user can read.
        Give secrets, such as proxy credentials or `giphy_key`, through
        {option}`programs.sapa.secretFiles` instead.
      '';
    };

    secretFiles = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = lib.literalExpression ''
        {
          proxy = config.sops.secrets.sapa-proxy.path;
        }
      '';
      description = ''
        Keys of `settings.json` whose string values are read at activation from
        these files, for example secrets decrypted by sops-nix or agenix, so
        they never enter the Nix store. Give each path as a string: a Nix path
        literal would be copied to the store. A trailing newline is dropped. A
        file that cannot be read leaves that key as it is, with a warning; a
        secret manager that decrypts after activation fills it on the next
        activation.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion = builtins.all (key: !(cfg.settings ? ${key})) (builtins.attrNames cfg.secretFiles);
        message = "programs.sapa: a key cannot be in both settings and secretFiles.";
      }
    ];

    home.packages = [ cfg.package ];

    # settings.json cannot be a store symlink: the app replaces it whole on
    # every change and keeps its own state in it.
    home.activation.sapaSettings = lib.mkIf (cfg.settings != { } || cfg.secretFiles != { }) (
      lib.hm.dag.entryAfter [ "writeBoundary" ] ''
        sapaDir=${lib.escapeShellArg configDir}
        sapaFile="$sapaDir/settings.json"
        run mkdir -p -m 700 "$sapaDir"
        if [[ ! -e "$sapaFile" ]]; then
          # A file without a version is migrated as one from older releases,
          # which would replace an explicit beige or black wallpaper.
          sapaBase='{"version":1}'
        elif sapaBase=$(${jq} -ce objects "$sapaFile" 2>/dev/null); then
          :
        else
          warnEcho "Sapa: $sapaFile is not a JSON object, leaving it unchanged"
          sapaBase=
        fi
        if [[ -z "$sapaBase" ]]; then
          :
        elif [[ -v DRY_RUN ]]; then
          echo "Would merge ${declared} into $sapaFile"
        else
          sapaSecrets=()
          ${lib.concatStrings (lib.mapAttrsToList readSecret cfg.secretFiles)}
          sapaTmp=$(mktemp "$sapaDir/.settings.json.XXXXXX")
          ${jq} --slurpfile __sapaDeclared ${declared} "''${sapaSecrets[@]}" \
            '. * $__sapaDeclared[0] * ($ARGS.named | del(.__sapaDeclared) | map_values(rtrimstr("\n")))' \
            <<< "$sapaBase" > "$sapaTmp"
          chmod 600 "$sapaTmp"
          mv "$sapaTmp" "$sapaFile"
        fi
        unset sapaDir sapaFile sapaBase sapaSecrets sapaTmp
      ''
    );
  };
}
