-- Pandoc Lua filter that turns a Markdown draft into calls to the Typst
-- functions that `document.typ` defines. Engross runs it. The comments
-- below describe the Markdown conventions that it recognizes.

local List = pandoc.List
local stringify = pandoc.utils.stringify

-- Values for placeholders, as a JSON object that engross passes in the
-- ENGROSS_FILTER_VALUES environment variable:
-- {"date of signing": "December 31, 2026"}.
local fill = {}
-- The placeholders that are still open, in document order.
local open = List{}
-- The document style: "formal", "plain", or "certificate".
local style

-- The fields that a signer fills in when signing with a signing service
-- that finds them by their markers' text, by the names of their markers:
-- {{signature}}, {{date}}, and so on.
local FIELDS = { signature = true, initials = true, name = true, date = true }
-- The kinds of the fields in the document, in document order.
local fields = List{}
-- What is wrong with the document's markers, which stops the build.
local problems = List{}

-- Paragraph openings that are set in bold, as in a board consent.
local LEAD_INS = {
  'Whereas,', 'Resolved,', 'Resolved Further,', 'Further Resolved,',
  'Now, Therefore,', 'In Witness Whereof,',
  'WHEREAS,', 'RESOLVED,', 'RESOLVED FURTHER,', 'FURTHER RESOLVED,',
  'NOW, THEREFORE,', 'IN WITNESS WHEREOF,',
}

-- Second-level headings that begin a new page with a centered title.
local ATTACHMENTS = { 'Exhibit', 'Schedule', 'Annex', 'Appendix', 'Attachment' }

-- Endings of a title that name a company, which goes on a line of its own.
local COMPANY_ENDINGS = {
  'Corporation', 'Corp%.', 'Inc%.', 'Incorporated', 'LLC', 'L%.L%.C%.',
  'LP', 'L%.P%.', 'Ltd%.', 'Limited', 'Company',
}

local function normalize(text)
  return (text:gsub('%s+', ' '):gsub('^ ', ''):gsub(' $', '')):lower()
end

-- Renders a list of inlines, or a list of blocks, as Typst markup.
local function typst(content)
  if #content == 0 then return '' end
  local blocks = content
  if pandoc.utils.type(content[1]) == 'Inline' then
    blocks = { pandoc.Plain(content) }
  end
  local text = pandoc.write(pandoc.Pandoc(blocks), 'typst',
                            { wrap_text = 'wrap-none' })
  return (text:gsub('%s+$', ''))
end

local function raw(text) return pandoc.RawBlock('typst', text) end
local function raw_inline(text) return pandoc.RawInline('typst', text) end

local function is_placeholder(el)
  return el.t == 'Span' and el.classes:includes('placeholder')
end

-- Wraps each [bracketed placeholder] in a Span of class "placeholder".
local function mark_placeholders(inlines)
  local out, inside = List{}, nil
  for _, el in ipairs(inlines) do
    if el.t == 'Str' then
      local text, pos = el.text, 1
      while true do
        local at = text:find(inside and ']' or '[', pos, true)
        if not at then break end
        local before = text:sub(pos, at - 1)
        if before ~= '' then
          local target = inside or out
          target:insert(pandoc.Str(before))
        end
        if inside then
          out:insert(pandoc.Span(inside, pandoc.Attr('', { 'placeholder' })))
          inside = nil
        else
          inside = List{}
        end
        pos = at + 1
      end
      local rest = text:sub(pos)
      if rest ~= '' then
        local target = inside or out
        target:insert(pandoc.Str(rest))
      end
    else
      local target = inside or out
      target:insert(el)
    end
  end
  if inside then  -- An opening bracket that is never closed stays as it is.
    out:insert(pandoc.Str('['))
    out:extend(inside)
  end
  return out
end

local function is_field(el)
  return el.t == 'Span' and el.classes:includes('field')
end

-- Wraps each {{marker}} in a Span of class "field". A marker may have
-- spaces inside its braces. A signing service rejects a PDF that has an
-- unknown marker or an unclosed one, so they are problems here.
local function mark_fields(inlines)
  local out, i = List{}, 1
  local function has_brace(text)
    return text:find('{{', 1, true) or text:find('}}', 1, true)
  end
  while i <= #inlines do
    local el = inlines[i]
    if el.t == 'Str' and has_brace(el.text) then
      -- Take in the words that follow, up to the one that closes a marker.
      local text, j = el.text, i
      while text:find('{{', 1, true) and not text:find('{{[^}]*}}')
            and inlines[j + 1]
            and (inlines[j + 1].t == 'Str' or inlines[j + 1].t == 'Space') do
        j = j + 1
        text = text .. (inlines[j].t == 'Str' and inlines[j].text or ' ')
        if j - i > 12 then break end
      end
      if not text:find('{{[^}]*}}') then text, j = el.text, i end
      while true do
        local before, name, after = text:match('^(.-){{%s*([^%s}]*)%s*}}(.*)$')
        if not before then break end
        local kind = name:lower()
        if before ~= '' then out:insert(pandoc.Str(before)) end
        if FIELDS[kind] then
          fields:insert(kind)
          out:insert(pandoc.Span({}, pandoc.Attr('', { 'field' },
                                                 { kind = kind })))
        else
          problems:insert('unknown marker {{' .. name .. '}}: the markers '
            .. 'are {{signature}}, {{initials}}, {{name}}, and {{date}}')
        end
        text = after
      end
      if has_brace(text) then
        problems:insert('a marker isn\'t closed, or runs across lines: '
          .. text)
      elseif text ~= '' then
        out:insert(pandoc.Str(text))
      end
      i = j
    else
      out:insert(el)
    end
    i = i + 1
  end
  return out
end

-- Replaces a placeholder with its value, when engross gives one.
local function fill_placeholder(span)
  if not is_placeholder(span) then return nil end
  local value = fill[normalize(stringify(span.content))]
  if value ~= nil then return pandoc.Str(tostring(value)) end
end

-- Marks a placeholder that is still open, and counts it.
local function open_placeholder(span)
  if not is_placeholder(span) then return nil end
  open:insert(stringify(span.content))
  return raw_inline('#placeholder[' .. typst(span.content) .. ']')
end

-- Splits a paragraph into its lines, at the hard line breaks.
local function lines_of(inlines)
  local lines = List{ List{} }
  for _, el in ipairs(inlines) do
    if el.t == 'LineBreak' then
      lines:insert(List{})
    else
      lines[#lines]:insert(el)
    end
  end
  return lines
end

-- Returns the label of a "Label: value" line and the inlines of its value.
local function field_of(line)
  for i, el in ipairs(line) do
    if el.t == 'Str' and el.text:match(':$') then
      local label = List{}
      for j = 1, i do label:insert(line[j]) end
      local value = List{}
      for j = i + 1, #line do value:insert(line[j]) end
      while value[1] and (value[1].t == 'Space' or value[1].t == 'SoftBreak') do
        value:remove(1)
      end
      return label, value
    elseif el.t ~= 'Str' and el.t ~= 'Space' and el.t ~= 'SoftBreak' then
      return nil
    end
  end
end

-- Returns text as a Typst string.
local function quoted(text)
  return '"' .. text:gsub('\\', '\\\\'):gsub('"', '\\"') .. '"'
end

-- A paragraph of "Label: value" lines is a signature block when its first
-- label is "Signature:", and a form to fill in when it has placeholders or
-- fields. In either, a placeholder is a blank, and a field runs to the end
-- of its line.
--
-- A signature block whose "Signature:" is a placeholder is signed offline,
-- by the party that its "Name:" line names. Its rule and its blanks are
-- marked with that name and with the label of their line, so that
-- `engross --sign NAME` finds where to sign.
local function field_block(para)
  local lines = lines_of(para.content)
  if #lines < 2 then return nil end
  local label = field_of(lines[1])
  if not label then return nil end
  local signature = normalize(stringify(label)) == 'signature:'
  local placeholders = false
  para:walk{ Span = function(span)
    if is_placeholder(span) or is_field(span) then placeholders = true end
  end }
  if not signature and not placeholders then return nil end

  local blank = { Span = function(span)
    if is_placeholder(span) then return raw_inline('#blank()') end
    if is_field(span) then
      return raw_inline('#field("' .. span.attributes.kind
                        .. '", width: 1fr)')
    end
  end }
  -- The name of the party who signs the block offline, if any.
  local signer = nil
  local _, first = field_of(lines[1])
  if signature and (#first == 0
                    or (#first == 1 and is_placeholder(first[1]))) then
    for _, line in ipairs(lines) do
      local name, value = field_of(line)
      local open = false
      pandoc.Inlines(value or {}):walk{ Span = function(span)
        if is_placeholder(span) or is_field(span) then open = true end
      end }
      if name and normalize(stringify(name)) == 'name:' and #value > 0
         and not open then
        signer = quoted(stringify(value))
      end
    end
  end
  -- A blank of that party's, marked with the label of its line.
  local function marked(name)
    local kind = quoted(normalize(stringify(name)):gsub(':$', ''))
    return { Span = function(span)
      if is_placeholder(span) then
        return raw_inline('#blank(mark: (' .. kind .. ', ' .. signer .. '))')
      end
      return blank.Span(span)
    end }
  end

  local rendered, sign = List{}, 'none'
  for i, line in ipairs(lines) do
    local name, value = field_of(line)
    if signature and i == 1 then
      if #value == 1 and is_field(value[1]) then
        -- The field stands on the rule to sign over, and is as wide.
        sign = '[#field("' .. value[1].attributes.kind .. '", width: 100%)]'
      elseif not (#value == 1 and is_placeholder(value[1])) and #value > 0 then
        sign = '[' .. typst(pandoc.Inlines(value):walk(blank)) .. ']'
      end
    else
      local filter = (signer and name) and marked(name) or blank
      rendered:insert('[' .. typst(pandoc.Inlines(line):walk(filter)) .. ']')
    end
  end
  local kind = signature and 'signature' or 'form'
  return pandoc.Div({}, pandoc.Attr('', { kind }, {
    sign = sign, signer = signer or 'none',
    lines = table.concat(rendered, ', ') .. ',',
  }))
end

-- A paragraph that is nothing but a placeholder is a drafting note.
local function note_of(para)
  if #para.content == 1 and is_placeholder(para.content[1]) then
    open:insert(stringify(para.content[1].content))
    return pandoc.Div({}, pandoc.Attr('', { 'note' }, {
      body = typst(para.content[1].content),
    }))
  end
end

local function is_bold_only(block)
  return block and block.t == 'Para' and #block.content == 1
    and block.content[1].t == 'Strong'
end

-- Returns the lead-in that a paragraph begins with, in bold, and the rest.
local function lead_in(inlines)
  for _, phrase in ipairs(LEAD_INS) do
    local words, matches, at = List{}, true, 1
    for word in phrase:gmatch('%S+') do words:insert(word) end
    for i, word in ipairs(words) do
      local el = inlines[at]
      if not (el and el.t == 'Str' and el.text == word) then
        matches = false
        break
      end
      at = at + 1
      if i < #words then
        local gap = inlines[at]
        if not (gap and (gap.t == 'Space' or gap.t == 'SoftBreak')) then
          matches = false
          break
        end
        at = at + 1
      end
    end
    if matches then
      local rest = List{}
      for i = at, #inlines do rest:insert(inlines[i]) end
      return phrase, rest
    end
  end
end

-- Returns the level and the label of a numbered clause, such as "2.1",
-- "(a)", "(ii)", or the "A." of a recital.
local previous_letter
local function clause_of(inlines)
  local first, second = inlines[1], inlines[2]
  if not (first and first.t == 'Str' and second
          and (second.t == 'Space' or second.t == 'SoftBreak')) then
    return nil
  end
  local label = first.text
  if label:match('^%d+%.%d+%.?$') or label:match('^%u%.$') then
    previous_letter = nil
    return 1, label
  elseif label:match('^%(%d+%)$') then
    return 2, label
  elseif label:match('^%(%l+%)$') then
    local follows = { ['(i)'] = '(h)', ['(v)'] = '(u)', ['(x)'] = '(w)' }
    local roman = label:match('^%([ivx]+%)$')
      and not (follows[label] and follows[label] == previous_letter)
    if roman then return 3, label end
    previous_letter = label
    return 2, label
  end
end

local function without(inlines, count)
  local rest = List{}
  for i = count + 1, #inlines do rest:insert(inlines[i]) end
  return rest
end

local function has_line_break(inlines)
  for _, el in ipairs(inlines) do
    if el.t == 'LineBreak' then return true end
  end
  return false
end

-- Typesets a top-level paragraph.
local function paragraph(para, face)
  local inlines = para.content
  if style == 'certificate' and face and not has_line_break(inlines)
     and #stringify(inlines) <= 64 then
    return raw('#centered[' .. typst(inlines) .. ']'), 'centered'
  end
  if is_bold_only(para) then
    return raw('#caption[' .. typst(inlines) .. ']'), 'caption'
  end
  if stringify(inlines):match('___') then
    return raw('#ragged[' .. typst(inlines) .. ']'), 'p'
  end
  if style == 'plain' or style == 'certificate' or has_line_break(inlines) then
    return raw('#p(0)[' .. typst(inlines) .. ']'), 'p'
  end
  local phrase, rest = lead_in(inlines)
  if phrase then
    return raw('#p(1)[#strong[' .. typst({ pandoc.Str(phrase) }) .. '] '
               .. typst(rest) .. ']'), 'p'
  end
  local level, label = clause_of(inlines)
  if level then
    return raw('#clause(' .. level .. ', [' .. typst({ pandoc.Str(label) })
               .. '])[' .. typst(without(inlines, 2)) .. ']'), 'clause'
  end
  return raw('#p(1)[' .. typst(inlines) .. ']'), 'p'
end

-- Typesets the title, with "of" and a company's name on lines of their own.
local function title(header)
  local inlines = header.content
  local text = stringify(inlines)
  local lines = { typst(inlines) }
  if not has_line_break(inlines) then
    local head, name = text:match('^(.+) of (.-)$')
    if head then
      for _, ending in ipairs(COMPANY_ENDINGS) do
        if name:match('%f[%w]' .. ending .. '$') then
          lines = { typst({ pandoc.Str(head) }), 'of',
                    typst({ pandoc.Str(name) }) }
          -- A long title also breaks before its last "of the".
          local first, second = head:match('^(.+) (of the .-)$')
          if first and #head > 48 then
            lines = { typst({ pandoc.Str(first) }),
                      typst({ pandoc.Str(second) }), 'of',
                      typst({ pandoc.Str(name) }) }
          end
          break
        end
      end
    end
  end
  return raw('#title(' .. '[' .. table.concat(lines, '], [') .. '])')
end

-- Typesets a second-level heading.
local function section(header)
  local text = stringify(header.content)
  for _, kind in ipairs(ATTACHMENTS) do
    local label, rest = text:match('^(' .. kind .. '%s+%w+)%s*[:.]?%s*(.*)$')
    if label then
      return raw('#attachment([' .. typst({ pandoc.Str(label) }) .. '], ['
                 .. typst({ pandoc.Str(rest) }) .. '])')
    end
  end
  local label, rest = text:match('^(Article%s+%w+)%s*[:.]?%s*(.*)$')
  if label then
    return raw('#article([' .. typst({ pandoc.Str(label) }) .. '], ['
               .. typst({ pandoc.Str(rest) }) .. '])')
  end
  header.identifier = ''
  if style == 'certificate' then
    return List{ raw('#pagebreak(weak: true)'), header }
  end
  return header
end

-- Typesets a table. One whose header row is empty has no header. The
-- column with the longest text takes up the width that the others leave.
local function table_of(tbl)
  local simple = pandoc.utils.to_simple_table(tbl)
  local aligns, widths = List{}, List{}
  for _, align in ipairs(simple.aligns) do
    aligns:insert(({ AlignRight = 'right', AlignCenter = 'center' })[align]
                  or 'left')
    widths:insert(0)
  end
  local function cell_of(cell, column)
    widths[column] = math.max(widths[column], #stringify(cell))
    return '[' .. typst(cell) .. ']'
  end
  local header, has_header = List{}, false
  for column, cell in ipairs(simple.headers) do
    if stringify(cell) ~= '' then has_header = true end
    header:insert(cell_of(cell, column))
  end
  local cells = List{}
  for _, row in ipairs(simple.rows) do
    local rendered = List{}
    for column, cell in ipairs(row) do
      rendered:insert(cell_of(cell, column))
    end
    cells:insert('  ' .. table.concat(rendered, ', ') .. ',')
  end
  local widest = 1
  for column, width in ipairs(widths) do
    if width > widths[widest] then widest = column end
  end
  local columns = List{}
  for column = 1, #widths do
    columns:insert(column == widest and '1fr' or 'auto')
  end
  return raw('#record-table(\n  columns: (' .. table.concat(columns, ', ')
    .. ',),\n  aligns: (' .. table.concat(aligns, ', ') .. ',),\n  header: '
    .. (has_header and ('(' .. table.concat(header, ', ') .. ',)') or 'none')
    .. ',\n' .. table.concat(cells, '\n') .. '\n)')
end

function Pandoc(doc)
  local json = os.getenv('ENGROSS_FILTER_VALUES')
  if json and json ~= '' then
    for key, value in pairs(pandoc.json.decode(json)) do
      fill[normalize(key)] = value
    end
  end

  -- Find the placeholders, fill in those that have a value, and set apart
  -- the drafting notes and the signature blocks and forms, whose
  -- placeholders become blanks to fill in by hand.
  doc = doc:walk{ Inlines = mark_placeholders }
  doc = doc:walk{ Span = fill_placeholder }

  -- Find the fields to sign with a signing service, which needs a
  -- document to have a signature among them.
  doc = doc:walk{ Inlines = mark_fields }
  if #fields > 0 and not fields:includes('signature') then
    problems:insert('it has a {{' .. fields[1] .. '}} to fill in, but no '
      .. '{{signature}}')
  end
  if #problems > 0 then
    for _, problem in ipairs(problems) do
      io.stderr:write(problem .. '\n')
    end
    os.exit(1)
  end
  local signed = false
  for i, block in ipairs(doc.blocks) do
    if block.t == 'Para' then
      local div = note_of(block) or field_block(block)
      if div then
        doc.blocks[i] = div
        if div.classes:includes('signature') then signed = true end
      end
    end
  end
  doc = doc:walk{ Span = open_placeholder }
  doc = doc:walk{ Span = function(span)
    if is_field(span) then
      return raw_inline('#field("' .. span.attributes.kind .. '")')
    end
  end }

  -- Keep a short link on one line, rather than break it at a dot or slash.
  doc = doc:walk{ Link = function(link)
    if #stringify(link.content) <= 40 then
      return { raw_inline('#box['), link, raw_inline(']') }
    end
  end }

  -- Choose the style.
  local heading = ''
  for _, block in ipairs(doc.blocks) do
    if block.t == 'Header' and block.level == 1 then
      heading = stringify(block.content)
      break
    end
  end
  style = doc.meta.style and stringify(doc.meta.style)
  if not style then
    if heading:match('Stock Certificate$') or heading:match('Unit Certificate$')
       or heading:match('Share Certificate$') then
      style = 'certificate'
    else
      style = signed and 'formal' or 'plain'
    end
  end

  -- Typeset the top-level blocks.
  local out, kinds = List{}, List{}
  local function emit(block, kind)
    out:insert(block)
    kinds:insert(kind or block.t)
  end
  local face, signatures = true, 0
  for i, block in ipairs(doc.blocks) do
    local following = doc.blocks[i + 1]
    if block.t == 'Header' and block.level == 1 then
      emit(title(block), 'title')
    elseif block.t == 'Header' and block.level == 2 then
      face = false
      local result = section(block)
      if result.t then emit(result, 'heading') else
        for _, item in ipairs(result) do emit(item, 'heading') end
      end
    elseif block.t == 'Header' then
      block.identifier = ''
      emit(block, 'heading')
    elseif block.t == 'Div' and block.classes:includes('note') then
      emit(raw('#note[' .. block.attributes.body .. ']'), 'note')
    elseif block.t == 'Div' and block.classes:includes('form') then
      emit(raw('#form(' .. block.attributes.lines .. ')'), 'form')
    elseif block.t == 'Div' and block.classes:includes('signature') then
      local caption = 'none'
      if kinds[#kinds] == 'caption-held' then
        caption = '[' .. typst(out[#out].content) .. ']'
        out:remove(#out)
        kinds:remove(#kinds)
      end
      local text = '#signature(caption: ' .. caption .. ', sign: '
        .. block.attributes.sign .. ', signer: ' .. block.attributes.signer
        .. ', ' .. block.attributes.lines .. ')'
      signatures = signatures + 1
      -- Keep the first signature block on the page of the sentence
      -- that introduces it.
      if signatures == 1 and kinds[#kinds] == 'p'
         and #out[#out].text < 900 then
        text = '#block(breakable: false)[\n' .. out[#out].text .. '\n\n'
          .. text .. '\n]'
        out:remove(#out)
        kinds:remove(#kinds)
      end
      emit(raw(text), 'signature')
    elseif block.t == 'Para' then
      if is_bold_only(block) and following and following.t == 'Div'
         and following.classes:includes('signature') then
        emit(block, 'caption-held')
      else
        emit(paragraph(block, face))
      end
    elseif block.t == 'Table' then
      emit(table_of(block), 'table')
    elseif block.t == 'RawBlock' and block.format == 'html'
       and block.text:match('^<!%-%-%s*pagebreak%s*%-%->') then
      emit(raw('#pagebreak(weak: true)'), 'pagebreak')
    else
      emit(block)
    end
  end
  doc.blocks = out

  doc.meta.title = pandoc.MetaString(heading)
  doc.meta.style = pandoc.MetaString(style)

  -- Report the open placeholders and the fields to engross.
  for _, text in ipairs(open) do
    io.stderr:write('open: ' .. text:gsub('%s+', ' ') .. '\n')
  end
  for _, kind in ipairs(fields) do
    io.stderr:write('field: ' .. kind .. '\n')
  end
  return doc
end
