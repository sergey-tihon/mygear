local MODEL = "immurok IK-1"

local function observe(ctx, endpoint)
  local bytes, err = ctx.capabilities.bluetooth:read(endpoint, "battery")
  if err then
    return { id = "battery", status = "error", error = err }
  end
  if #bytes ~= 1 or bytes[1] > 100 then
    return {
      id = "battery",
      status = "error",
      error = { code = "bluetooth_error", message = "Invalid IK-1 battery level." },
    }
  end
  return { id = "battery", status = "ok", value = bytes[1] }
end

return {
  configure = function(settings)
    if type(settings) ~= "table" or next(settings) ~= nil then
      error("immurok IK-1 does not accept settings.")
    end

    return {
      discover = function(ctx)
        local bt = ctx.capabilities.bluetooth
        local scan, err = bt:enumerate()
        if err then
          return { error = err }
        end
        if #scan.errors > 0 then
          return { error = scan.errors[1] }
        end

        local endpoint
        for _, candidate in ipairs(scan.endpoints) do
          if candidate.productName == MODEL then
            if endpoint then
              return {
                error = { code = "ambiguous_device", message = "More than one immurok IK-1 is visible." },
              }
            end
            endpoint = candidate
          end
        end
        if not endpoint then
          return { devices = {} }
        end

        local ready, connect_error = bt:connect(endpoint)
        if connect_error then
          return { error = connect_error }
        end
        if not ready then
          return {
            error = { code = "device_unavailable", message = "Waiting for the immurok IK-1 Bluetooth connection." },
          }
        end

        return {
          devices = {
            {
              id = "immurok-ik-1",
              kind = "authenticator",
              label = MODEL,
              endpoints = { endpoint },
              identityPolicy = "same",
              pollIntervalMs = 60000,
              characteristics = {
                {
                  id = "battery",
                  label = "Battery",
                  spec = { kind = "number", minimum = 0, maximum = 100, integer = true, unit = "%" },
                  access = { read = true, write = false, notify = false },
                  writes = {},
                },
              },
              onRefresh = function(refresh_ctx)
                return { updates = { observe(refresh_ctx, endpoint) } }
              end,
            },
          },
        }
      end,
    }
  end,
}
